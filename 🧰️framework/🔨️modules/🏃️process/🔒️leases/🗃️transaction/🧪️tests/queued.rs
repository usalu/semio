use crate::{database_path, LeaseTransactionError, QueueRegistration, SCHEMA};
use rusqlite::Connection;
use std::{fs, path::{Path, PathBuf}};

pub(crate) fn seed(directory: &Path, resource: &str, catalog: bool) {
    let path = database_path(directory, resource).unwrap();
    let database = Connection::open(path).unwrap();
    let policy = &SCHEMA["definitions"]["RetirementPolicy"]["properties"];
    database.pragma_update(None, "application_id", policy["applicationId"]["const"].as_i64().unwrap()).unwrap();
    database.execute_batch(policy["tableSql"]["const"].as_str().unwrap()).unwrap();
    database.execute("INSERT INTO semio_resource_lease VALUES(1,1,?1)", [resource]).unwrap();
    if catalog {
        let schema: serde_json::Value = serde_json::from_str(include_str!("../../♻️retirement/🧭️continuation/🧬️schema/🔣️.json")).unwrap();
        database.execute_batch(schema["definitions"]["Policy"]["const"]["tableSql"].as_str().unwrap()).unwrap();
        database.execute_batch("INSERT INTO semio_resource_retirement VALUES(1,''),(2,'')").unwrap();
    }
}

#[test]
fn registered_readers_verify_their_own_ticket_and_earlier_arrivals() {
    let corpus: serde_json::Value = serde_json::from_str(include_str!("queued-reader.json")).unwrap();
    let scratch = std::env::var_os("SEMIO_TEST_ARTIFACT_DIR").map(PathBuf::from).unwrap_or_else(std::env::temp_dir);
    let home = fs::canonicalize(scratch).unwrap().join(format!("qr-{}",std::process::id()));
    let claims = home.join("claims");
    fs::create_dir_all(&claims).unwrap();
    let resource = "native-fixed-image:fixture";
    seed(&home, resource, false);
    seed(&home, "resource-directory-admission:v1", false);
    seed(&claims, "resource-directory-admission:v1", false);
    seed(&home, "resource-retirement-catalog:v2", true);
    for row in corpus.as_array().unwrap() {
        let case = row["case"].as_str().unwrap();
        let mut reader = QueueRegistration::try_publish_reader(&home, resource, "test", &|| false).unwrap();
        let claim = reader.ticket().claim(&home, resource).unwrap();
        let before = claim.ticket_path.parent().unwrap().join("0000000000-0000001-predecessor");
        match case {
            "earlier-shared-cohort" | "earlier-writer" => {
                let mode = if case == "earlier-writer" { "exclusive" } else { "shared" };
                fs::write(&before,serde_json::json!({"version":1,"pid":1,"mode":mode,"sharedCohort":mode=="shared"}).to_string()).unwrap();
            }
            "earlier-unreadable" => fs::write(&before,"{").unwrap(),
            "replaced-own-row" => {
                fs::rename(&claim.ticket_path, home.join("previous")).unwrap();
                fs::write(&claim.ticket_path,"{}").unwrap();
            }
            "rewritten-own-row" => fs::write(&claim.ticket_path,"{}").unwrap(),
            "ordinary" | "cancelled" => (),
            other => panic!("unknown case {other}"),
        }
        let verdict = match reader.try_grant(&|| case == "cancelled") {
            Ok(Some(_)) => "held", Ok(None) => "waiting",
            Err(LeaseTransactionError::Invalid) => "invalid", Err(LeaseTransactionError::Cancelled) => "cancelled",
            Err(other) => panic!("unexpected outcome {other:?}"),
        };
        assert_eq!(verdict, row["outcome"].as_str().unwrap(), "{case}");
        if case == "ordinary" {
            let cases: serde_json::Value = serde_json::from_str(include_str!("binding.json")).unwrap();
            let grant = reader.try_grant(&|| false).unwrap().unwrap();
            for binding in cases.as_array().unwrap() {
                let directory = home.join(binding["directory"].as_str().unwrap());
                let key = if binding["resource"] == "graph" { resource } else { "unrelated" };
                assert_eq!(grant.covers(&directory, key), binding["covered"].as_bool().unwrap(), "{}", binding["case"]);
            }
        }
        #[cfg(unix)]
        if case == "ordinary" {
            let path = database_path(&home, resource).unwrap();
            let original = home.join("held.sqlite");
            let grant = reader.try_grant(&|| false).unwrap().unwrap();
            fs::rename(&path, &original).unwrap();
            seed(&home, resource, false);
            assert!(!grant.covers(&home, resource));
            assert!(matches!(reader.try_grant(&|| false), Err(LeaseTransactionError::Invalid)));
            fs::rename(original, path).unwrap();
        }
        let closed = reader.close();
        if case == "replaced-own-row" {
            assert_eq!(closed, Err(LeaseTransactionError::Invalid));
            assert_eq!(fs::read(&claim.ticket_path).unwrap(),b"{}");
            fs::remove_file(&claim.ticket_path).unwrap();
        } else { closed.unwrap(); }
        assert!(!claim.database.exists());
        if before.exists() { fs::remove_file(before).unwrap(); }
    }
    fs::remove_dir_all(home).unwrap();
}
