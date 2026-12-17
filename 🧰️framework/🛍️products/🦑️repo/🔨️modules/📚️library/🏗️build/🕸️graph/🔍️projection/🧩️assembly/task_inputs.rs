//! 📥️ Projects owner-local task inputs from an authenticated project frame and graph tail.

use super::{End, project_frame, record};
use crate::projection::current::{HeadError, planning_project};
use semio_framework_schema_validator::JsonValue;
use serde_json::{Value, json};
use std::collections::BTreeSet;

fn status(code: i32) -> HeadError {
    match code { 130 => HeadError::Cancelled, 2 => HeadError::Corrupt, _ => HeadError::Unsupported }
}

fn rooted(pattern: &str) -> bool {
    let path = pattern.strip_prefix('!').unwrap_or(pattern);
    path.starts_with("{projectRoot}/") || path.starts_with("{workspaceRoot}/")
}

fn owner_local(project: &Value, target: &str, global: &Value, cancelled: &dyn Fn() -> bool) -> Result<(), HeadError> {
    let unsupported = HeadError::Unsupported;
    let task = project["targets"].get(target).ok_or(unsupported)?;
    let Some(inputs) = task.get("inputs").filter(|row| !row.is_null()) else { return Ok(()); };
    let inputs = inputs.as_array().ok_or(unsupported)?;
    let named = &project["namedInputs"];
    let lookup_group = |name: &str| named.get(name).or_else(|| global.get(name));
    let mut pending = vec![(None, inputs.iter())];
    let mut active = BTreeSet::new();
    let mut visited = BTreeSet::new();
    while let Some((group, items)) = pending.last_mut() {
        if cancelled() { return Err(HeadError::Cancelled); }
        let Some(input) = items.next() else {
            if let Some(name) = *group { active.remove(name); }
            pending.pop();
            continue;
        };
        let name = match input {
            Value::String(name) if !name.starts_with('^') => name.as_str(),
            Value::Object(object) if object.len() == 1 => {
                if ["env", "runtime", "dependentTasksOutputFiles"].iter().any(|key| object.get(*key).is_some_and(Value::is_string)) ||
                    object.get("externalDependencies").and_then(Value::as_array).is_some_and(|names| names.iter().all(Value::is_string)) ||
                    object.get("fileset").and_then(Value::as_str).is_some_and(rooted) { continue; }
                let name = object.get("input").and_then(Value::as_str).ok_or(unsupported)?;
                if lookup_group(name).is_none() && name != "default" { return Err(unsupported); }
                name
            }
            _ => return Err(unsupported),
        };
        if let Some(values) = lookup_group(name) {
            if active.contains(name) { return Err(unsupported); }
            if visited.insert(name) {
                active.insert(name);
                pending.push((Some(name), values.as_array().ok_or(unsupported)?.iter()));
            }
        } else if name != "default" && !rooted(name) {
            return Err(unsupported);
        }
    }
    Ok(())
}

pub(crate) fn document(graph: &Value, target: &str, projects: &[String], targets: &[String],
    cancelled: &dyn Fn() -> bool) -> Result<String, HeadError> {
    let request = json!({"target":target,"projectOrder":projects,"targetOrder":targets});
    let answer = semio_framework_repo_task_model::task_inputs(graph, &request, 75, cancelled).map_err(status)?;
    let answer: Value = serde_json::from_slice(&answer).map_err(|_| HeadError::Corrupt)?;
    answer["document"].as_str().map(str::to_owned).ok_or(HeadError::Unsupported)
}

pub(crate) fn render(frames: &[u8], manifest: &JsonValue, project: &str, key: &str, target: &str,
    cancelled: &dyn Fn() -> bool) -> Result<String, HeadError> {
    if cancelled() { return Err(HeadError::Cancelled); }
    let (member, tail) = project_frame::checked_member(frames, manifest, project, cancelled).map_err(status)?;
    let end: End<'_> = record(std::str::from_utf8(tail).map_err(|_| HeadError::Corrupt)?).map_err(status)?;
    if end.kind != "end" { return Err(HeadError::Corrupt); }
    let groups: Value = serde_json::from_str(end.named_inputs.get()).map_err(|_| HeadError::Corrupt)?;
    if !groups.is_object() { return Err(HeadError::Corrupt); }
    let row: Value = serde_json::from_str(member.project.get()).map_err(|_| HeadError::Corrupt)?;
    owner_local(&row, key, &groups, cancelled)?;
    let mut order = Vec::new();
    let owner = planning_project(&row, &|name| name == key, &mut order)?;
    let graph = json!({"version":1,"projects":{(project):owner},"dependencies":[],"namedInputs":groups});
    document(&graph, target, &[project.into()], &order, cancelled)
}

#[cfg(test)]
mod tests {
    use super::*;
    use semio_framework_schema_validator::{JsonBufferBounds, parse_bounded_buffer};

    #[test]
    fn one_owner_inputs_match_full_projection_or_preserve_its_fallback() {
        let cases: Value = serde_json::from_str(include_str!("../🧪️tests/scoped-task-inputs.json")).unwrap();
        for row in cases["rows"].as_array().unwrap() {
            let name = row["name"].as_str().unwrap();
            let fragment = "a".repeat(64);
            let mut target = json!({"execution":{"kind":"noop"},"configurations":{"release":{"execution":{}}}});
            if let Some(inputs) = row.get("inputs") { target["inputs"] = inputs.clone(); }
            let owner = json!({"name":"app","root":"app","namedInputs":row.get("ownerGroups").cloned().unwrap_or_else(||json!({})),
                "targets":{"build":target}});
            let global = row.get("globalGroups").cloned().unwrap_or_else(||json!({}));
            let edges = json!([{"source":"app","target":"lib","type":"static"}]);
            let member = json!({"kind":"member","name":"app","fragment":fragment,"project":owner});
            let end = json!({"kind":"end","dependencies":edges,"namedInputs":global,"externalNodes":{},"unavailable":[]});
            let frames = format!("{member}\n{end}\n");
            let manifest = json!({"owners":{"app":{"kind":"project","fragment":fragment,"root":"app","targets":["build"]}}}).to_string();
            let manifest = parse_bounded_buffer(&manifest, JsonBufferBounds::for_bytes(manifest.len()), &|| false).unwrap();
            let actual = render(frames.as_bytes(), &manifest, "app", "build", "app:build:release", &|| row["cancelled"] == true);
            if row["cancelled"] == true {
                assert_eq!(actual, Err(HeadError::Cancelled), "{name}");
            } else if row["fallback"] == true {
                assert_eq!(actual, Err(HeadError::Unsupported), "{name}");
            } else {
                let mut targets = Vec::new();
                let view = planning_project(&owner, &|key| key == "build", &mut targets).unwrap();
                let full = json!({"version":1,"projects":{"app":view,"lib":{"root":"lib","targets":{}}},
                    "dependencies":edges,"namedInputs":global});
                let expected = document(&full, "app:build:release", &["app".into(),"lib".into()], &targets, &|| false);
                assert_eq!(actual, expected, "{name}");
                assert_eq!(serde_json::from_str::<Value>(&actual.unwrap()).unwrap(), row["expected"], "{name}");
            }
        }
    }

    #[test]
    #[ignore = "requires locally retained pinned generation"]
    fn projects_the_physically_pinned_test_target() {
        use semio_framework_hash::sha256_hex;
        use std::{fs, io::{Read, Seek, SeekFrom}, path::PathBuf};
        let fixture: Value = serde_json::from_str(include_str!("../🧪️tests/scoped-task-inputs.json")).unwrap();
        let pin = &fixture["live"];
        let directory = PathBuf::from(std::env::var_os("SEMIO_SCOPED_INPUTS_PIN").unwrap());
        let read = |key| pin[key].as_str().unwrap();
        let before = fs::read(directory.join("current.json")).unwrap();
        assert_eq!(sha256_hex(&before), read("head"));
        let head: Value = serde_json::from_slice(&before).unwrap();
        assert_eq!(head["generation"], pin["generation"]);
        assert_eq!(head["manifest"], pin["manifest"]);
        let text = fs::read_to_string(directory.join("m").join(format!("{}.json", read("manifest")))).unwrap();
        assert_eq!(sha256_hex(text.as_bytes()), read("manifest"));
        let manifest = parse_bounded_buffer(&text, JsonBufferBounds::for_bytes(text.len()), &|| false).unwrap();
        assert_eq!(manifest["assembly"]["sha256"], read("assembly"));
        let receipt = &manifest["assembly"];
        let mut file = fs::File::open(directory.join("o").join(format!("{}.graph", read("assembly")))).unwrap();
        assert_eq!(file.metadata().unwrap().len(), receipt["bytes"].as_u64().unwrap());
        let frame = &receipt["projectFrames"][read("owner")];
        assert_eq!(frame["sha256"], read("frame"));
        let mut bytes = Vec::new();
        for row in [frame, &receipt["end"]] {
            file.seek(SeekFrom::Start(row["offset"].as_u64().unwrap())).unwrap();
            let length = row["length"].as_u64().unwrap();
            let start = bytes.len();
            assert_eq!(file.by_ref().take(length).read_to_end(&mut bytes).unwrap() as u64, length);
            assert_eq!(sha256_hex(&bytes[start..]), row["sha256"].as_str().unwrap());
        }
        let target = format!("{}:{}:{}", read("owner"), read("target"), read("configuration"));
        let output = render(&bytes, &manifest, read("owner"), read("target"), &target, &|| false).unwrap();
        assert_eq!(serde_json::from_str::<Value>(&output).unwrap(), pin["expected"]);
        let reference = std::env::var_os("SEMIO_SCOPED_INPUTS_REFERENCE").map(fs::read_to_string).transpose().unwrap();
        if let Some(reference) = reference { assert_eq!(format!("{output}\n"), reference); }
        assert_eq!(fs::read(directory.join("current.json")).unwrap(), before);
        println!("{output}");
    }
}
