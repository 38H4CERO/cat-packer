use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::error::Error;
use std::fs::File;
use std::io::BufReader;
use std::path::Path;
use crate::common::TextComponent;

const FILENAME: &str = "pack.mcmeta";

#[derive(Debug, Deserialize, Serialize)]
pub struct MCMeta {
    pub pack: Pack,

    #[serde(rename = "catharsis:pack/v1")]
    pub catharsis_pack: CatharsisPack,

    #[serde(rename = "fabric:overlays")]
    pub fabric_overlays: FabricOverlays,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct Pack {
    pub min_format: u32,
    pub max_format: u32,
    pub description: TextComponent,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct CatharsisPack {
    pub id: String,
    pub version: String,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub config_command: Option<String>,

    #[serde(default)]
    pub pack_required_for_config: bool,

    #[serde(default)]
    pub disable_derived_ids: bool,

    #[serde(default = "default_true")]
    pub override_hypixel_pack: bool,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub selected_title: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub selected_description: Option<TextComponent>,

    #[serde(default, skip_serializing_if = "HashMap::is_empty")]
    pub dependencies: HashMap<String, String>,
}

#[derive(Debug, Deserialize, Serialize, Default)]
pub struct FabricOverlays {
    pub entries: Vec<Entry>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct Entry {
    pub directory: String,
    pub condition: Condition,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(tag = "condition")]
pub enum Condition {
    #[serde(rename = "catharsis:config")]
    Config {
        pack: String,
        id: String,

        #[serde(skip_serializing_if = "Option::is_none")]
        value: Option<String>,
    },

    #[serde(rename = "fabric:and")]
    And {
        values: Vec<Condition>,
    },

    #[serde(rename = "fabric:or")]
    Or {
        values: Vec<Condition>,
    },

    #[serde(rename = "fabric:not")]
    Not {
        value: Box<Condition>,
    },

    #[serde(rename = "fabric:true")]
    True,
}

fn default_true() -> bool {
    true
}

pub fn read_mcmeta(
    path: impl AsRef<Path>,
) -> Result<MCMeta, Box<dyn Error>> {
    let file = File::open(path)?;
    let reader = BufReader::new(file);

    Ok(serde_json::from_reader(reader)?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn serde() -> Result<(), Box<dyn std::error::Error>> {
        let cwd = std::env::current_dir()?;

        println!("Working directory: {}", cwd.display());
        println!("Looking for: {}", cwd.join(FILENAME).display());

        let loaded = read_mcmeta(FILENAME)?;

        //println!("{loaded:#?}");

        Ok(())
    }

    #[test]
    fn deserialize_mcmeta() -> Result<(), Box<dyn Error>> {
        let loaded = read_mcmeta(FILENAME)?;

        assert_eq!(loaded.pack.min_format, 88);
        assert_eq!(loaded.pack.max_format, 300);

        assert_eq!(loaded.catharsis_pack.id, "skyblock_dark_mode");
        assert_eq!(loaded.catharsis_pack.version, "2.1");

        assert!(loaded.catharsis_pack.pack_required_for_config);
        assert!(loaded.catharsis_pack.override_hypixel_pack);
        assert!(!loaded.catharsis_pack.disable_derived_ids);

        assert_eq!(
            loaded.catharsis_pack.dependencies
                .get("catharsis")
                .map(String::as_str),
            Some(">=1.0.0-beta.21")
        );

        assert_eq!(loaded.fabric_overlays.entries.len(), 17);

        println!("{loaded:#?}");

        Ok(())
    }

    #[test]
    fn deserialize_compound_condition() -> Result<(), Box<dyn Error>> {
        let loaded = read_mcmeta(FILENAME)?;

        let entry = loaded.fabric_overlays.entries
            .iter()
            .find(|entry| entry.directory == "fire_vanilla")
            .expect("Missing fire_vanilla overlay");

        match &entry.condition {
            Condition::And { values } => {
                assert_eq!(values.len(), 2);
            }

            _ => panic!("Expected an AND condition"),
        }

        Ok(())
    }
}