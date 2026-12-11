//! 🧪️ A URI can follow only the exact displayed picture and its captured raster.
use super::*;
fn identity(value:&serde_json::Value)->SceneIdentity{SceneIdentity{instance:value["instance"].as_u64().unwrap() as u32,base:value["base"].as_u64().unwrap(),generation:value["generation"].as_u64().unwrap(),revision:[value["revisionByte"].as_u64().unwrap() as u8;32]}}
#[test]
fn mounted_raster_stamp_rejects_replaced_visuals(){let fixture:serde_json::Value=serde_json::from_str(include_str!("🔣️.json")).unwrap();let row=&fixture["stamp"];let stamp=Stamp{source:identity(row),build:row["build"].as_u64().unwrap(),index:row["index"].as_u64().unwrap() as usize,address:row["address"].as_u64().unwrap() as usize};for row in fixture["cases"].as_array().unwrap(){assert_eq!(stamp.matches(identity(row),row["build"].as_u64().unwrap(),row["address"].as_u64().unwrap() as usize),row["accepted"].as_bool().unwrap(),"{}",row["name"]);}}
