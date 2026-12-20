//! 🧪 Verifies full retained checkout content against an independent fixture.

use super::*;
use std::fs;
use std::path::PathBuf;

struct Fixture(PathBuf);

impl Drop for Fixture {
    fn drop(&mut self) { let _ = fs::remove_dir_all(&self.0); }
}

#[test]
fn closed_checkout_refuses_missing_extra_and_unverified_sources() {
    let stamp = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos();
    let fixture = Fixture(std::env::temp_dir().join(format!("retained-closed-{}-{stamp}", std::process::id())));
    let cases: Vec<Value> = serde_json::from_str(include_str!("closed.json")).unwrap();
    let file_digest = semio_framework_hash::sha256_hex(b"body");
    for (index, row) in cases.iter().enumerate() {
        let top = fixture.0.join(index.to_string());
        let base = top.join("c");
        let origin = top.join("workspace");
        fs::create_dir_all(base.join(".locks")).unwrap();
        fs::create_dir(&origin).unwrap();
        let paths = row["rows"].as_array().unwrap();
        let content = paths.iter().map(|path| {
            let path = path.as_str().unwrap();
            if row["link"] == true { format!("l\t{path}\t../external\n") }
            else { format!("f\t{path}\t{file_digest}\t-\n") }
        }).collect::<String>();
        let digest = semio_framework_hash::sha256_hex(content.as_bytes());
        let root = base.join(&digest[..12]);
        fs::create_dir(&root).unwrap();
        fs::write(root.join(".snapshot.rows"), &content).unwrap();
        let receipt = serde_json::json!({"version":1,"origin":origin,"digest":digest,"files":paths.len(),"links":0,"bytes":4});
        fs::write(root.join(".snapshot.json"), receipt.to_string()).unwrap();
        for (path, value) in row["entries"].as_object().unwrap() {
            let path = root.join(path);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(&path, value.as_str().unwrap()).unwrap();
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                fs::set_permissions(&path, fs::Permissions::from_mode(0o444)).unwrap();
            }
        }
        let held = HeldCheckoutLedger::acquire_in(&base, &origin, &digest, &|| false, &mut |_| {}).unwrap();
        let scope = held.verify_closed(&|| false, &mut |_, _| {});
        assert_eq!(scope.is_ok(), row["accepted"].as_bool().unwrap(), "{}", row["case"]);
        if let Ok(scope) = scope {
            assert_eq!(scope.digest(), digest);
            assert_eq!(scope.root(), root);
            assert!(scope.recheck(&|| false).is_ok());
            assert_eq!(scope.recheck(&|| true).unwrap_err().kind(), io::ErrorKind::Interrupted);
            let source = root.join("src/lib.rs");
            fs::rename(&source, top.join("previous-file")).unwrap();
            fs::write(&source, b"body").unwrap();
            assert!(scope.recheck(&|| false).is_err());
            fs::remove_file(&source).unwrap();
            fs::rename(top.join("previous-file"), &source).unwrap();
            let replaced = held.verify_closed(&|| false, &mut |_, _| {}).unwrap();
            fs::rename(root.join("src"), top.join("previous-dir")).unwrap();
            #[cfg(unix)]
            std::os::unix::fs::symlink(top.join("previous-dir"), root.join("src")).unwrap();
            #[cfg(not(unix))]
            {
                fs::create_dir(root.join("src")).unwrap();
                fs::write(root.join("src/lib.rs"), b"body").unwrap();
            }
            assert!(replaced.recheck(&|| false).is_err());
        }
    }
}
