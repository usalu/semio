use super::*;

#[test]
fn runtime_store_cancelled_observation() {
    let distribution = Value::Null;
    let stores = RuntimeStores { tools: PathBuf::new(), user: PathBuf::new(), archive: "abc",
        executable: "runtime", distribution: &distribution, maximum_extracted_bytes: 32 };
    assert_eq!(stores.locate(true, Some(&|| true)).unwrap_err().kind(), io::ErrorKind::Interrupted);
}

#[test]
fn runtime_store_priority() {
    let root = PathBuf::from(std::env::var_os("SEMIO_TEST_ARTIFACT_DIR").unwrap_or_else(|| std::env::temp_dir().into_os_string()))
        .join(format!("runtime-priority-{}", std::process::id()));
    let cases: Value = serde_json::from_str(include_str!("stores.json")).unwrap();
    let distribution = Value::Null;
    let stores = RuntimeStores { tools: root.join("tools"), user: root.join("user"), archive: "abc",
        executable: "runtime", distribution: &distribution, maximum_extracted_bytes: 32 };
    for row in cases["cases"].as_array().unwrap() {
        for (field, dir) in [("tools", &stores.tools), ("user", &stores.user)] {
            fs::create_dir_all(dir).unwrap();
            let exe = dir.join("runtime");
            fs::write(&exe, b"binary").unwrap();
            #[cfg(unix)] {
                use std::os::unix::fs::PermissionsExt;
                fs::set_permissions(&exe, fs::Permissions::from_mode(0o700)).unwrap();
            }
            let archive = if row[field] == true || row[field] == "oversized" { "abc" } else { "wrong" };
            let mut receipt = serde_json::json!({"archive":archive,"bytes":6}).to_string();
            if row[field] == "oversized" { receipt.push_str(&" ".repeat(8192)); }
            fs::write(dir.join(".toolchain.json"), receipt).unwrap();
        }
        let expected = match row["expected"].as_str() {
            Some("user") => Some(&stores.user),
            Some("platform") => Some(if cfg!(windows) { &stores.user } else { &stores.tools }),
            Some("toolsOnUnix") if !cfg!(windows) => Some(&stores.tools),
            _ => None,
        };
        assert_eq!(stores.locate(row["warm"].as_bool().unwrap(), None).unwrap(), expected.map(|dir| dir.join("runtime")));
    }
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn native_build_operation_matches_routing_fixture() {
    let rows: Value = serde_json::from_str(include_str!("native-build-operation.json")).unwrap();
    for row in rows.as_array().unwrap() {
        let args: Vec<String> = row["args"].as_array().unwrap().iter().map(|value| value.as_str().unwrap().to_owned()).collect();
        let expected = row["index"].as_u64().map(|value| value as usize);
        assert_eq!(native_build_operation_index(&args), expected, "{args:?}");
    }
}
