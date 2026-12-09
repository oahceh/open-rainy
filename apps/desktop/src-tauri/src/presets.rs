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

pub struct PresetStore {
    path: PathBuf,
    lock: Mutex<()>,
}

impl PresetStore {
    pub fn new(path: PathBuf) -> Self {
        Self {
            path,
            lock: Mutex::new(()),
        }
    }

    pub fn list(&self) -> Result<Vec<SavedPreset>, String> {
        let _guard = self.lock.lock().map_err(|_| "Preset lock poisoned".to_string())?;
        Ok(self.read_unlocked())
    }

    pub fn add(&self, input: SavePresetInput) -> Result<Vec<SavedPreset>, String> {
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

        let _guard = self.lock.lock().map_err(|_| "Preset lock poisoned".to_string())?;
        let mut items = self.read_unlocked();
        items.push(entry);
        self.write_unlocked(&items)?;
        Ok(items)
    }

    pub fn delete(&self, id: &str) -> Result<Vec<SavedPreset>, String> {
        let _guard = self.lock.lock().map_err(|_| "Preset lock poisoned".to_string())?;
        let mut items = self.read_unlocked();
        items.retain(|p| match p {
            SavedPreset::Solid { id: pid, .. } | SavedPreset::PerKey { id: pid, .. } => pid != id,
        });
        self.write_unlocked(&items)?;
        Ok(items)
    }

    fn read_unlocked(&self) -> Vec<SavedPreset> {
        let Ok(text) = fs::read_to_string(&self.path) else {
            return Vec::new();
        };
        serde_json::from_str(&text).unwrap_or_default()
    }

    fn write_unlocked(&self, items: &[SavedPreset]) -> Result<(), String> {
        if let Some(parent) = self.path.parent() {
            fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        let tmp = self.path.with_extension("json.tmp");
        let content = serde_json::to_string_pretty(items).map_err(|e| e.to_string())?;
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
    fn preset_crud_roundtrip() {
        let dir = std::env::temp_dir().join(format!("open_rainy_test_{}", new_preset_id()));
        let store = PresetStore::new(dir.join("presets.json"));

        assert!(store.list().unwrap().is_empty());
        let after_add = store
            .add(SavePresetInput::Solid {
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

        let after_del = store.delete(&id).unwrap();
        assert!(after_del.is_empty());
        let _ = fs::remove_dir_all(&dir);
    }
}
