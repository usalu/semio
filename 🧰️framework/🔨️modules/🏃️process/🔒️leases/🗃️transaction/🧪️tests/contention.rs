use crate::{LeaseTransactionError, QueueRegistration};
use super::queued::seed;
use super::Peer;
use std::{fs, path::PathBuf, sync::{atomic::{AtomicUsize, Ordering}, Arc, Mutex}, time::Duration};

#[test]
fn concurrent_queued_readers_never_see_a_transient_refusal() {
    let corpus: serde_json::Value = serde_json::from_str(include_str!("contention.json")).unwrap();
    let (threads, rounds, hold) = (corpus["threads"].as_u64().unwrap(), corpus["rounds"].as_u64().unwrap(), corpus["holdMilliseconds"].as_u64().unwrap());
    let resource = corpus["resource"].as_str().unwrap().to_owned();
    let scratch = std::env::var_os("SEMIO_TEST_ARTIFACT_DIR").map(PathBuf::from).unwrap_or_else(std::env::temp_dir);
    let home = fs::canonicalize(scratch).unwrap().join(format!("contention-{}", std::process::id()));
    let claims = home.join("claims");
    fs::create_dir_all(&claims).unwrap();
    seed(&home, &resource, false);
    seed(&home, "resource-directory-admission:v1", false);
    seed(&claims, "resource-directory-admission:v1", false);
    seed(&home, "resource-retirement-catalog:v2", true);
    let refused = Arc::new(Mutex::new(Vec::<String>::new()));
    let granted = Arc::new(AtomicUsize::new(0));
    let path = crate::database_path(&home, &resource).unwrap();
    let handles: Vec<_> = (0..threads).map(|thread| {
        let (home, resource, refused, granted, path) = (home.clone(), resource.clone(), refused.clone(), granted.clone(), path.clone());
        std::thread::spawn(move || {
            for round in 0..rounds {
                let owner = format!("t{thread}r{round}");
                let mut registration = loop {
                    match QueueRegistration::try_publish_reader(&home, &resource, &owner, &|| false) {
                        Ok(value) => break value,
                        Err(LeaseTransactionError::Busy) => std::thread::sleep(Duration::from_millis(1)),
                        Err(error) => { refused.lock().unwrap().push(format!("publish {error:?}")); return; }
                    }
                };
                loop {
                    match registration.try_grant(&|| false) {
                        Ok(Some(_)) => {
                            assert_eq!(Peer::spawn(&path, "exclusive", false).1, "busy", "a writer entered while a queued reader holds the resource");
                            granted.fetch_add(1, Ordering::Relaxed);
                            std::thread::sleep(Duration::from_millis(hold));
                            break;
                        }
                        Ok(None) => std::thread::sleep(Duration::from_millis(1)),
                        Err(error) => { refused.lock().unwrap().push(format!("grant {error:?}")); break; }
                    }
                }
                if let Err(error) = registration.close() { refused.lock().unwrap().push(format!("close {error:?}")); }
            }
        })
    }).collect();
    for handle in handles { handle.join().unwrap(); }
    let _ = fs::remove_dir_all(&home);
    assert!(refused.lock().unwrap().is_empty(), "transient refusals: {:?}", refused.lock().unwrap());
    assert_eq!(granted.load(Ordering::Relaxed) as u64, threads * rounds);
}
