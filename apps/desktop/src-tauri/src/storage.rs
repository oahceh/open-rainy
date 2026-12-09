use open_rainy_core::parse_color;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum SavedPreset {
    Solid {
        id: String,
        name: String,
        hex: String,
        brightness_pct: Option<u8>,
    },
    PerKey {
        id: String,
        name: String,
        led_map: BTreeMap<u8, String>,
    },
}

#[derive(Debug, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum SavePresetInput {
    Solid {
        name: String,
        hex: String,
        brightness_pct: Option<u8>,
    },
    PerKey {
        name: String,
        led_map: BTreeMap<u8, String>,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
struct StoreData {
    #[serde(default)]
    presets: Vec<SavedPreset>,
    #[serde(default)]
    profile_aliases: [String; 4],
}

pub struct AppStore {
    path: PathBuf,
    legacy_presets_path: Option<PathBuf>,
    lock: Mutex<()>,
}

impl AppStore {
    pub fn new(path: PathBuf) -> Self {
        let legacy = path.parent().map(|p| p.join("presets.json"));
        Self {
            path,
            legacy_presets_path: legacy,
            lock: Mutex::new(()),
        }
    }

    pub fn list_presets(&self) -> Result<Vec<SavedPreset>, String> {
        let _guard = self.lock.lock().map_err(|_| "Store lock poisoned".to_string())?;
        Ok(self.read_unlocked().presets)
    }

    pub fn add_preset(&self, input: SavePresetInput) -> Result<Vec<SavedPreset>, String> {
        let entry = match input {
            SavePresetInput::Solid {
                name,
                hex,
                brightness_pct,
            } => {
                let clean_name = name.trim().to_string();
                if clean_name.is_empty() {
                    return Err("预设名称不能为空".into());
                }
                let (r, g, b) = parse_color(&hex).map_err(|e| e.to_string())?;
                SavedPreset::Solid {
                    id: new_preset_id(),
                    name: clean_name,
                    hex: format!("#{r:02x}{g:02x}{b:02x}"),
                    brightness_pct: brightness_pct.map(|p| p.min(100)),
                }
            }
            SavePresetInput::PerKey { name, led_map } => {
                let clean_name = name.trim().to_string();
                if clean_name.is_empty() {
                    return Err("预设名称不能为空".into());
                }
                if led_map.is_empty() {
                    return Err("逐键预设缺少有效灯位配色".into());
                }
                let mut norm = BTreeMap::new();
                for (k, v) in led_map {
                    let (r, g, b) = parse_color(&v).map_err(|e| e.to_string())?;
                    norm.insert(k, format!("#{r:02x}{g:02x}{b:02x}"));
                }
                SavedPreset::PerKey {
                    id: new_preset_id(),
                    name: clean_name,
                    led_map: norm,
                }
            }
        };

        let _guard = self.lock.lock().map_err(|_| "Store lock poisoned".to_string())?;
        let mut data = self.read_unlocked();
        data.presets.push(entry);
        self.write_unlocked(&data)?;
        Ok(data.presets)
    }

    pub fn delete_preset(&self, id: &str) -> Result<Vec<SavedPreset>, String> {
        let _guard = self.lock.lock().map_err(|_| "Store lock poisoned".to_string())?;
        let mut data = self.read_unlocked();
        data.presets.retain(|p| match p {
            SavedPreset::Solid { id: pid, .. } | SavedPreset::PerKey { id: pid, .. } => pid != id,
        });
        self.write_unlocked(&data)?;
        Ok(data.presets)
    }

    pub fn get_profile_aliases(&self) -> Result<[String; 4], String> {
        let _guard = self.lock.lock().map_err(|_| "Store lock poisoned".to_string())?;
        Ok(self.read_unlocked().profile_aliases)
    }

    pub fn set_profile_alias(&self, slot: u8, alias: String) -> Result<[String; 4], String> {
        if slot >= 4 {
            return Err("配置槽索引必须为 0..3".into());
        }
        let clean = alias.trim().chars().take(48).collect::<String>();
        let _guard = self.lock.lock().map_err(|_| "Store lock poisoned".to_string())?;
        let mut data = self.read_unlocked();
        data.profile_aliases[slot as usize] = clean;
        self.write_unlocked(&data)?;
        Ok(data.profile_aliases)
    }

    fn read_unlocked(&self) -> StoreData {
        if let Ok(text) = fs::read_to_string(&self.path) {
            if let Ok(parsed) = serde_json::from_str::<StoreData>(&text) {
                return parsed;
            }
        }
        if let Some(ref legacy_path) = self.legacy_presets_path {
            if let Ok(legacy_text) = fs::read_to_string(legacy_path) {
                if let Ok(presets) = serde_json::from_str::<Vec<SavedPreset>>(&legacy_text) {
                    let migrated = StoreData {
                        presets,
                        profile_aliases: Default::default(),
                    };
                    let _ = self.write_unlocked(&migrated);
                    return migrated;
                }
            }
        }
        StoreData::default()
    }

    fn write_unlocked(&self, data: &StoreData) -> Result<(), String> {
        if let Some(parent) = self.path.parent() {
            fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        let tmp = self.path.with_extension("json.tmp");
        let content = serde_json::to_string_pretty(data).map_err(|e| e.to_string())?;
        fs::write(&tmp, content).map_err(|e| e.to_string())?;
        fs::rename(&tmp, &self.path).map_err(|e| e.to_string())?;
        Ok(())
    }
}

fn new_preset_id() -> String {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    format!("p-{nanos:x}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn store_preset_crud_and_aliases() {
        let dir = std::env::temp_dir().join(format!("open_rainy_store_{}", new_preset_id()));
        let store = AppStore::new(dir.join("open_rainy_store.json"));

        assert!(store.list_presets().unwrap().is_empty());
        let after_add = store
            .add_preset(SavePresetInput::Solid {
                name: "工作蓝".into(),
                hex: "#2D60FF".into(),
                brightness_pct: Some(80),
            })
            .unwrap();
        assert_eq!(after_add.len(), 1);
        let id = match &after_add[0] {
            SavedPreset::Solid { id, hex, .. } => {
                assert_eq!(hex, "#2d60ff");
                id.clone()
            }
            _ => panic!("expected solid"),
        };

        let aliases = store.set_profile_alias(1, "  FPS 游戏  ".into()).unwrap();
        assert_eq!(aliases[1], "FPS 游戏");
        assert_eq!(store.get_profile_aliases().unwrap()[1], "FPS 游戏");

        let after_del = store.delete_preset(&id).unwrap();
        assert!(after_del.is_empty());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn migrates_legacy_presets_json() {
        let dir = std::env::temp_dir().join(format!("open_rainy_mig_{}", new_preset_id()));
        fs::create_dir_all(&dir).unwrap();
        let legacy = vec![SavedPreset::Solid {
            id: "legacy-1".into(),
            name: "暖白".into(),
            hex: "#ffe4b5".into(),
            brightness_pct: Some(50),
        }];
        fs::write(
            dir.join("presets.json"),
            serde_json::to_string_pretty(&legacy).unwrap(),
        )
        .unwrap();

        let store = AppStore::new(dir.join("open_rainy_store.json"));
        let loaded = store.list_presets().unwrap();
        assert_eq!(loaded.len(), 1);
        assert!(dir.join("open_rainy_store.json").exists());
        let _ = fs::remove_dir_all(&dir);
    }
}
