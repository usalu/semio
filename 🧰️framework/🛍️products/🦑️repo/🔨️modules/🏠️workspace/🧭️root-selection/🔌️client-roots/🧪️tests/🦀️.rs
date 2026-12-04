//! 🧪️ Validates URI spelling and the scope of client-provided repositories.
use super::*;
use serde_json::Value;

#[test]
fn client_file_uri_vectors_are_cross_platform() {
    let vectors: Vec<Value> = serde_json::from_str(include_str!("../🧫️fixtures/file-roots.json")).unwrap();
    for row in vectors {
        let uri = row["uri"].as_str().unwrap();
        assert_eq!(local_file_path(uri, false).as_deref(), row["unix"].as_str(), "{uri}");
        assert_eq!(local_file_path(uri, true).as_deref(), row["windows"].as_str(), "{uri}");
    }
}

fn uri(root: &Path) -> String {
    let path = root.to_string_lossy().replace('\\', "/");
    let encoded = path.bytes().map(|byte| match byte {
        b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'_' | b'-' | b'.' | b':' | b'/' => String::from(byte as char),
        _ => format!("%{byte:02X}"),
    }).collect::<String>();
    format!("file://{}{encoded}", if path.starts_with('/') { "" } else { "/" })
}

#[test]
fn roots_offer_only_the_disclosed_directory_and_deduplicate_aliases() {
    let artifacts = std::env::var_os("SEMIO_TEST_ARTIFACT_DIR").map_or_else(std::env::temp_dir, PathBuf::from);
    let directory = artifacts.join(format!("cr-{}", std::process::id()));
    struct Scratch(PathBuf);
    impl Drop for Scratch {
        fn drop(&mut self) { let _ = fs::remove_dir_all(&self.0); }
    }
    let _scratch = Scratch(directory.clone());
    let first = directory.join("repo one");
    let first_child = first.join("source");
    let second = directory.join("repo two");
    let invalid = directory.join("unpaired");
    for path in [&first_child, &second, &invalid] { fs::create_dir_all(path).unwrap(); }
    for root in [&first, &second] {
        fs::write(root.join("📋️project.json"), "{}").unwrap();
        fs::write(root.join("package.json"), r#"{"workspaces":[]}"#).unwrap();
    }
    fs::write(invalid.join("package.json"), r#"{"workspaces":[]}"#).unwrap();
    let first_uri = uri(&first);
    assert_eq!(
        select_mcp_client_root([uri(&invalid).as_str(), first_uri.as_str(), first_uri.replace("file://", "file://localhost").as_str()]).unwrap(),
        select_repo_root(&first, Some(&first)).unwrap()
    );
    assert_eq!(select_mcp_client_root([uri(&first_child).as_str()]).unwrap_err(), UNKNOWN);
    assert_eq!(select_mcp_client_root([first_uri.as_str(), uri(&second).as_str()]).unwrap_err(), AMBIGUOUS);
    #[cfg(unix)]
    {
        std::os::unix::fs::symlink(first.join("📋️project.json"), invalid.join("📋️project.json")).unwrap();
        assert_eq!(select_mcp_client_root([uri(&invalid).as_str()]).unwrap_err(), UNKNOWN);
    }
}
