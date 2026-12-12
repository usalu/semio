use semio_s_artifact_process_process3d_model as _m;
#[test]
fn zz_temp_handle_tool() {
    let Ok(list) = std::env::var("P3D_TOOL_IN") else { return };
    let mut out = String::new();
    for path in std::fs::read_to_string(&list).unwrap().lines().filter(|line| !line.is_empty()) {
        let text = std::fs::read_to_string(path).unwrap();
        let parsed: Result<semio_s_artifact_process_process3d_model::snapshot::Process3dSnapshot, String> = if path.ends_with(".json") {
            semio_framework_pack_json::from_json_str(&text, semio_framework_pack_json::JsonMemberPolicy::Reject).map_err(|error| error.to_string())
        } else {
            semio_s_artifact_process_process3d_model::standards::v1::subsets::any::io::text::snapshot::parse_dsl(&text).map_err(|error| format!("{error:?}"))
        };
        match parsed {
            Ok(snapshot) => {
                let scene = semio_s_artifact_process_process3d_model::snapshot::process_working_scene_from_snapshot(&snapshot);
                let derived = semio_s_artifact_process_process3d_model::snapshot::process_working_scene_to_snapshot(&scene, snapshot.workshop.clone());
                let tools: Vec<&str> = derived.tool_solids.iter().map(|handle| handle.child_id.as_str()).collect();
                let old_tools: Vec<&str> = snapshot.tool_solids.iter().map(|handle| handle.child_id.as_str()).collect();
                if !path.ends_with(".json") {
                    std::fs::write(format!("{}.printed", std::env::var("P3D_TOOL_OUT").unwrap()), semio_s_artifact_process_process3d_model::standards::v1::subsets::any::io::text::snapshot::print_dsl(&snapshot)).unwrap();
                }
                out.push_str(&format!("{path}\t{}\t{}\t{}\n", derived.steps.child_id, if tools == old_tools { "tools-same" } else { "TOOLS-DIFFER" }, snapshot.steps.child_id));
            }
            Err(error) => out.push_str(&format!("{path}\tERR\t{}\n", error.replace('\n', " "))),
        }
    }
    std::fs::write(std::env::var("P3D_TOOL_OUT").unwrap(), out).unwrap();
}
