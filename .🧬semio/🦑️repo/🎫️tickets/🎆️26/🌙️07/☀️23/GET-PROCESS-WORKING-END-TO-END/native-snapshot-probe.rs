use semio_s_artifact_process_process3d_model::snapshot::{process_working_scene_from_snapshot, process_working_scene_to_snapshot};
use semio_s_artifact_process_process3d_model::standards::v1::subsets::any::io::text::snapshot::{parse_dsl, print_dsl};
use std::{env, fs, path::Path};

fn main() {
    let root = env::args_os().nth(1).expect("Pass the Process 3D subset directory");
    let root = Path::new(&root);
    for (path, count, flow) in [
        ("🖼️assets/🎬️demo/🗣️.dsl.semio", 4, "steps-flow-49527654852c7810"),
        ("📚️examples/📜️texts/🦀️.rs", 4, "steps-flow-731de264afe63496"),
        ("🖼️assets/🌲️concrete-forest/🗣️.dsl.semio", 7, "steps-flow-1c6baaf998aa4059"),
    ] {
        let source = fs::read_to_string(root.join(path)).expect(path);
        let text = if path.ends_with(".rs") {
            source.split_once("r#\"").expect("Plate literal").1.split_once("\"#").expect("Plate literal terminator").0
        } else {
            &source
        };
        let document = parse_dsl(text).unwrap_or_else(|fault| panic!("{path}: {fault:?}"));
        assert_eq!(document.step_payloads.len(), count, "{path}");
        assert_eq!(document.steps.child_id, flow, "{path}");
        assert_eq!(document.workshop.machines.iter().map(|machine| machine.id.as_str()).collect::<Vec<_>>(), ["saw", "drill", "attacher"], "{path}");
        let mut input = document.stock_id.clone();
        for step in &document.step_payloads {
            assert_eq!(step.input, input, "{path}");
            input = format!("{}#0", step.id);
        }
        let scene = process_working_scene_from_snapshot(&document);
        assert_eq!(process_working_scene_to_snapshot(&scene, document.workshop.clone()), document, "{path}");
        assert_eq!(parse_dsl(&print_dsl(&document)).expect("Printed document parses"), document, "{path}");
        println!("{path} passed with {count} steps");
    }
}
