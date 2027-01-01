use super::*;

#[test]
fn only_exact_mounted_brep_commands_are_eligible() {
    use semio_framework::manifest::CommandOwnerAddress;
    let rows: Vec<serde_json::Value> = serde_json::from_str(include_str!("mounted-command.json")).unwrap();
    for row in rows {
        let plugin = row["plugin"].as_str().unwrap().to_string();
        let app = row["app"].as_str().unwrap().to_string();
        let owner = match row["owner"].as_str().unwrap() {
            "app" => CommandOwnerAddress::App { plugin_id: plugin, app_id: app },
            "mode" => CommandOwnerAddress::Mode { plugin_id: plugin, app_id: app, mode_id: "mode".into() },
            _ => CommandOwnerAddress::Plugin { plugin_id: plugin },
        };
        assert_eq!(native_command_needs_custody(&owner, row["command"].as_str().unwrap(), "block", "s.block.block3d@1/*#editor"), row["expected"].as_bool().unwrap());
    }
}


#[test]
fn puzzle_export_operation_custody_is_exactly_scoped() {
    use semio_framework::manifest::CommandOwnerAddress;
    let rows: Vec<serde_json::Value> = serde_json::from_str(include_str!("mounted-range-command.json")).unwrap();
    for row in rows {
        let plugin = row["plugin"].as_str().unwrap().to_string();
        let app = row["app"].as_str().unwrap().to_string();
        let owner_plugin = row["ownerPlugin"].as_str().unwrap_or(&plugin).to_string();
        let owner_app = row["ownerApp"].as_str().unwrap_or(&app).to_string();
        let owner = match row["owner"].as_str().unwrap() {
            "app" => CommandOwnerAddress::App { plugin_id: owner_plugin, app_id: owner_app },
            "mode" => CommandOwnerAddress::Mode { plugin_id: owner_plugin, app_id: owner_app, mode_id: "mode".into() },
            _ => CommandOwnerAddress::Plugin { plugin_id: owner_plugin },
        };
        assert_eq!(native_command_needs_custody(&owner, row["command"].as_str().unwrap(), row["plugin"].as_str().unwrap(), row["app"].as_str().unwrap()), row["expected"].as_bool().unwrap(), "{}", row["name"]);
    }
}
