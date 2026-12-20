use super::*;

struct Fixture(PathBuf);

impl Fixture {
    fn new() -> Self {
        let stamp = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos();
        let root = std::env::temp_dir().join(format!("retained-{}-{stamp}", std::process::id()));
        std::fs::create_dir(&root).unwrap();
        Self(root)
    }
}

impl Drop for Fixture {
    fn drop(&mut self) { let _ = std::fs::remove_dir_all(&self.0); }
}

fn stage(parent: &Path, rows: &str, digest: &str, origin: &Path, content: &str) -> PathBuf {
    let generation = parent.join(&digest[..12]);
    std::fs::create_dir(&generation).unwrap();
    let receipt = serde_json::json!({"version":1,"origin":origin,"digest":digest,"files":1,"links":0,"bytes":1});
    std::fs::write(generation.join(".snapshot.json"), receipt.to_string()).unwrap();
    match content {
        "exact" => std::fs::write(generation.join(".snapshot.rows"), rows).unwrap(),
        "drift" => std::fs::write(generation.join(".snapshot.rows"), "changed").unwrap(),
        "absent" => {}
        _ => panic!("Unknown fixture"),
    }
    generation
}

#[test]
fn retained_checkout_requires_exact_ledger_and_origin() {
    let fixture = Fixture::new();
    let data: Value = serde_json::from_str(include_str!("retained-ledger.json")).unwrap();
    let digest = data["digest"].as_str().unwrap();
    let rows = data["rows"].as_str().unwrap();
    for (index, row) in data["cases"].as_array().unwrap().iter().enumerate() {
        let top = fixture.0.join(index.to_string());
        let base = top.join("c");
        let origin = top.join("workspace");
        std::fs::create_dir_all(base.join(".locks")).unwrap();
        std::fs::create_dir(&origin).unwrap();
        let generation = stage(&base, rows, digest, &top.join(row["origin"].as_str().unwrap()), row["rows"].as_str().unwrap());
        if row["receipt"] != digest {
            let replaced = serde_json::json!({"version":1,"origin":origin,"digest":row["receipt"],"files":1,"links":0,"bytes":1});
            std::fs::write(generation.join(".snapshot.json"), replaced.to_string()).unwrap();
        }
        let mut scanned = 0;
        let result = HeldCheckoutLedger::acquire_in(&base, &origin, row["expected"].as_str().unwrap(), &|| false, &mut |at| scanned = at);
        assert_eq!(result.is_ok(), row["accepted"].as_bool().unwrap(), "{}", row["name"]);
        if let Ok(held) = result {
            assert_eq!(held.root(), generation);
            assert_eq!(held.digest(), digest);
            assert_eq!(scanned, rows.len() as u64);
            held.recheck(&|| false).unwrap();
            std::fs::write(generation.join(".snapshot.rows"), "changed while held").unwrap();
            assert!(held.recheck(&|| false).is_err());
        }
    }
}

#[test]
fn exclusive_probe() {
    let (Some(directory), Ok(id)) = (std::env::var_os("SEMIO_SNAPSHOT_LEASE_TEST_DIRECTORY"), std::env::var("SEMIO_SNAPSHOT_LEASE_TEST_ID")) else { return };
    let resource = format!("checkout-snapshot:{id}");
    let status = match Lease::try_acquire(Path::new(&directory), &resource, true, &|| false) {
        Ok(_) => "held",
        Err(LeaseTransactionError::Busy) => "busy",
        Err(error) => panic!("Probe error: {error:?}"),
    };
    println!("snapshot lease {status}");
}

#[test]
fn shared_snapshot_lease_excludes_retirement_until_drop() {
    let fixture = Fixture::new();
    let origin = fixture.0.join("workspace");
    std::fs::create_dir(&origin).unwrap();
    let base = short_base::checkout_snapshot_base(&origin, None, Some(&fixture.0)).unwrap();
    std::fs::create_dir_all(base.join(".locks")).unwrap();
    let data: Value = serde_json::from_str(include_str!("retained-ledger.json")).unwrap();
    let digest = data["digest"].as_str().unwrap();
    let id = data["generation"].as_str().unwrap();
    stage(&base, data["rows"].as_str().unwrap(), digest, &origin, "exact");
    let cancelled = HeldCheckoutLedger::acquire(&origin, digest, None, Some(&fixture.0), &|| true, &mut |_| {});
    assert_eq!(cancelled.err().unwrap().kind(), io::ErrorKind::Interrupted);
    let held = HeldCheckoutLedger::acquire(&origin, digest, None, Some(&fixture.0), &|| false, &mut |_| {}).unwrap();
    let contender = |status| {
        let result = std::process::Command::new(std::env::current_exe().unwrap())
            .args(["--exact", "tests::exclusive_probe", "--nocapture"])
            .env("SEMIO_SNAPSHOT_LEASE_TEST_DIRECTORY", base.join(".locks"))
            .env("SEMIO_SNAPSHOT_LEASE_TEST_ID", id)
            .output().unwrap();
        assert!(result.status.success(), "{}", String::from_utf8_lossy(&result.stderr));
        assert!(String::from_utf8_lossy(&result.stdout).contains(status));
    };
    contender("snapshot lease busy");
    drop(held);
    contender("snapshot lease held");
}

#[test]
fn required_files_match_exact_retained_rows_and_keep_their_stamps() {
    let fixture = Fixture::new();
    let cases: Value = serde_json::from_str(include_str!("retained-inputs.json")).unwrap();
    let sha = semio_framework_hash::sha256_hex(b"locked bytes");
    for (index, row) in cases.as_array().unwrap().iter().enumerate() {
        let top = fixture.0.join(index.to_string());
        let base = top.join("c");
        let origin = top.join("workspace");
        std::fs::create_dir_all(base.join(".locks")).unwrap();
        std::fs::create_dir(&origin).unwrap();
        let rows = row["row"].as_str().unwrap().replace("{sha}", &sha);
        let digest = semio_framework_hash::sha256_hex(rows.as_bytes());
        let generation = stage(&base, &rows, &digest, &origin, "exact");
        if let Some(file) = row["file"].as_str() {
            std::fs::write(generation.join(file), row["actual"].as_str().unwrap()).unwrap();
        }
        let held = HeldCheckoutLedger::acquire_in(&base, &origin, &digest, &|| false, &mut |_| {}).unwrap();
        let result = held.require_files(&[row["path"].as_str().unwrap()], 64, &|| false);
        assert_eq!(result.is_ok(), row["accepted"].as_bool().unwrap(), "{}", row["name"]);
        if let Ok(inputs) = result {
            held.recheck_files(&inputs, &|| false).unwrap();
            assert!(held.recheck_files(&inputs, &|| true).is_err());
            std::fs::write(generation.join("Cargo.lock"), "changed after verification").unwrap();
            assert!(held.recheck_files(&inputs, &|| false).is_err());
        }
    }
}
