use serde_json::{json, Value};
use std::fs;

#[test]
fn ticket_read_commands_address_the_requested_documents() {
    let corpus: Value = serde_json::from_str(include_str!("../🧫️fixtures/🎫️ticket-read/🔣️.json")).unwrap();
    let parent = std::env::var_os("SEMIO_TEST_ARTIFACT_DIR").map_or_else(std::env::temp_dir, std::path::PathBuf::from);
    let root = parent.join(format!("ticket-read-{}", std::process::id()));
    fs::create_dir_all(&parent).unwrap();
    fs::create_dir(&root).unwrap();
    for path in corpus["workspaceFiles"].as_array().unwrap() {
        let file = root.join(path.as_str().unwrap());
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(file, "").unwrap();
    }
    let ticket_dir = semio_framework_repo_workspace::tickets_dir_for_root(&root);
    for row in corpus["tickets"].as_array().unwrap() {
        let date: Vec<_> = row["date"].as_str().unwrap().split('/').collect();
        let directory = ticket_dir.join(format!("🎆️{}/🌙️{}/☀️{}", date[0], date[1], date[2])).join(row["slug"].as_str().unwrap());
        fs::create_dir_all(&directory).unwrap();
        fs::write(directory.join("🎫️ticket.json"), row["document"].to_string()).unwrap();
    }
    for case in corpus["cases"].as_array().unwrap() {
        let mut args = vec!["--repo".to_owned(), root.to_str().unwrap().into(), "--json".into(), "ticket".into()];
        args.extend(case["args"].as_array().unwrap().iter().map(|value| value.as_str().unwrap().to_owned()));
        let (mut output, mut errors) = (Vec::new(), Vec::new());
        let status = super::run_with(&args, &mut output, &mut errors, false);
        if case["error"] == true {
            assert_ne!(status, 0, "{args:?}");
            continue;
        }
        assert_eq!(status, 0, "{args:?} {}", String::from_utf8_lossy(&errors));
        let result: Value = serde_json::from_slice(&output).unwrap();
        if let Some(fields) = case["ticketFields"].as_object() {
            for (field, expected) in fields {
                assert_eq!(result["ticket"].get(field), Some(expected), "{args:?} {field}");
            }
        } else {
            let slugs: Vec<_> = match result["repo"]["tickets"].as_array() {
                Some(tickets) => tickets.iter().map(|t| t["slug"].clone()).collect(),
                None => vec![result["ticket"]["slug"].clone()],
            };
            assert_eq!(json!(slugs), case["slugs"], "{args:?}");
        }
    }
    fs::remove_dir_all(&root).unwrap();
}
