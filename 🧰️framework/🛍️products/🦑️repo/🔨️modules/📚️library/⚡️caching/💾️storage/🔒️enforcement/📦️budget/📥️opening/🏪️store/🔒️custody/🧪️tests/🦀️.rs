use super::*;
use std::fs;
#[test]
fn original_image_and_mapping_resources() {
    let cases: serde_json::Value = serde_json::from_str(include_str!("bindings.json")).unwrap();
    for case in cases.as_array().unwrap() {
        let keys = GraphStoreLeaseKeys::from_names(case["directory"].as_str().unwrap(), case["root"].as_str().unwrap());
        assert_eq!(keys.image(), case["image"].as_str().unwrap());
        assert_eq!(keys.mapping(), case["mapping"].as_str().unwrap());
    }
}
#[test]
fn rejects_alias_spellings_that_name_another_queue() {
    let image = std::env::temp_dir().join("graph");
    assert!(GraphStoreLeaseKeys::for_image(&image).is_ok());
    let separator = std::path::MAIN_SEPARATOR;
    for suffix in [format!("{separator}."), format!("{separator}"), format!("{separator}..{separator}graph")] {
        let path = format!("{}{suffix}", image.display());
        assert!(GraphStoreLeaseKeys::for_image(Path::new(&path)).is_err(), "{path}");
    }
}

#[cfg(unix)]
fn link(source: &Path, target: &Path, _: bool) { std::os::unix::fs::symlink(source, target).unwrap(); }
#[cfg(windows)]
fn link(source: &Path, target: &Path, directory: bool) {
    if directory { std::os::windows::fs::symlink_dir(source, target).unwrap(); }
    else { std::os::windows::fs::symlink_file(source, target).unwrap(); }
}

#[test]
fn namespace_identity_across_callback() {
    use crate::request::with_namespace_identity;
    use semio_framework_repo_cache_store::GraphReservationError as Error;
    let cases: serde_json::Value = serde_json::from_str(include_str!("namespace.json")).unwrap();
    let scratch = std::env::var_os("SEMIO_TEST_ARTIFACT_DIR").map(std::path::PathBuf::from).unwrap_or_else(std::env::temp_dir);
    let home = scratch.join(format!("ns-{}", std::process::id()));
    fs::create_dir(&home).unwrap();
    for row in cases.as_array().unwrap() {
        let base = home.join(row["name"].as_str().unwrap());
        fs::create_dir(&base).unwrap();
        let data = base.join("data");
        let old = base.join("old");
        let foreign = base.join("foreign");
        fs::create_dir(&foreign).unwrap();
        match row["before"].as_str().unwrap() {
            "missing" => (),
            "symlink" => link(&foreign, &data, true),
            "file" => fs::write(&data, b"file").unwrap(),
            "directory" => fs::create_dir(&data).unwrap(),
            other => panic!("{other}"),
        }
        let cancel = std::cell::Cell::new(false);
        let outcome = with_namespace_identity(&data, &|| cancel.get(), || {
            match row["during"].as_str().unwrap() {
                "none" => (),
                "error" => return Err(Error::Invalid),
                "cancel" => cancel.set(true),
                "image-fail" => return Err(Error::Unsupported),
                "replace" => { fs::rename(&data, &old).unwrap(); fs::create_dir(&data).unwrap(); }
                "remove" => fs::remove_dir(&data).unwrap(),
                "symlink" => { fs::rename(&data, &old).unwrap(); link(&old, &data, true); }
                other => panic!("{other}"),
            }
            Ok(())
        });
        let result = match outcome {
            Ok(()) => "accepted", Err(Error::Unavailable(_)) => "unavailable", Err(Error::Changed) => "changed",
            Err(Error::Cancelled) => "cancelled", Err(Error::Invalid) => "callback-error", Err(Error::Unsupported) => "image-error",
            Err(Error::ImageMissing(_)) => "image-missing", Err(Error::LeaseBusy) => "lease-busy",
        };
        assert_eq!(Some(result), row["outcome"].as_str(), "{row}");
    }
    fs::remove_dir_all(home).unwrap();
}

#[cfg(unix)]
mod journal_custody {
    use super::*;
    use semio_framework_process_lease_transaction::LeaseWriteTransaction;
    use semio_framework_repo_cache_store::{storage_definitions, Charge, DirectoryAttachment};
    use std::os::unix::fs::MetadataExt;
    use std::time::{Duration, Instant};

    const FILESYSTEM: u64 = 33_554_432;
    const PHYSICAL: u64 = 34_603_008;
    const BYTES: u64 = 33_554_432;
    const ALLOCATION: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
    const POLICY: &str = include_str!("../../../../../../../../../../../../🔨️modules/🏃️process/🔒️leases/🧭️order/🔣️policy.json");
    const TICKET: &str = include_str!("../../../../../../../../../../../../🔨️modules/🏃️process/🔒️leases/🧬️schema/📜️ticket.json");
    const CATALOG: &str = include_str!("../../../../../../../../../../../../🔨️modules/🏃️process/🔒️leases/♻️retirement/🧭️continuation/🧬️schema/🔣️.json");

    fn seed(directory: &Path, resource: &str, catalog: bool) {
        let path = semio_framework_process_lease_transaction::database_path(directory, resource).unwrap();
        let database = rusqlite::Connection::open(path).unwrap();
        let ticket: serde_json::Value = serde_json::from_str(TICKET).unwrap();
        let policy = &ticket["definitions"]["RetirementPolicy"]["properties"];
        database.pragma_update(None, "application_id", policy["applicationId"]["const"].as_i64().unwrap()).unwrap();
        database.execute_batch(policy["tableSql"]["const"].as_str().unwrap()).unwrap();
        database.execute("INSERT INTO semio_resource_lease VALUES(1,1,?1)", [resource]).unwrap();
        if catalog {
            let schema: serde_json::Value = serde_json::from_str(CATALOG).unwrap();
            database.execute_batch(schema["definitions"]["Policy"]["const"]["tableSql"].as_str().unwrap()).unwrap();
            database.execute_batch("INSERT INTO semio_resource_retirement VALUES(1,''),(2,'')").unwrap();
        }
    }

    fn lease_namespace(namespace: &Path, resources: &[&str]) {
        let ticket: serde_json::Value = serde_json::from_str(TICKET).unwrap();
        let admission = ticket["definitions"]["RetirementPolicy"]["properties"]["admissionResource"]["const"].as_str().unwrap().to_owned();
        let catalog = ticket["definitions"]["ClaimRetentionPolicy"]["properties"]["resource"]["const"].as_str().unwrap().to_owned();
        let claims = namespace.join("claims");
        fs::create_dir_all(&claims).unwrap();
        seed(namespace, &admission, false);
        seed(&claims, &admission, false);
        seed(namespace, &catalog, true);
        for resource in resources { seed(namespace, resource, false); }
    }

    struct Fixture { home: PathBuf, image: PathBuf, namespace: PathBuf }

    impl Drop for Fixture {
        fn drop(&mut self) { let _ = fs::remove_dir_all(&self.home); }
    }

    fn fixture(name: &str) -> Fixture {
        let scratch = std::env::var_os("SEMIO_TEST_ARTIFACT_DIR").map(PathBuf::from).unwrap_or_else(std::env::temp_dir).canonicalize().unwrap();
        let home = scratch.join(format!("{name}{}", std::process::id()));
        let _ = fs::remove_dir_all(&home);
        let (image, namespace) = (home.join("g"), home.join("l"));
        fs::create_dir_all(image.join("m")).unwrap();
        fs::create_dir(image.join("v")).unwrap();
        fs::create_dir(&namespace).unwrap();
        let placeholder = fs::symlink_metadata(image.join("v")).unwrap();
        let underlying = format!(r#"{{"dev":"{}","ino":"{}","mode":{}}}"#, placeholder.dev(), placeholder.ino(), placeholder.mode());
        fs::write(image.join("fixed.dir"), format!("{{\"version\":1,\"kind\":\"directory-partition\",\"filesystemBytes\":{FILESYSTEM},\"maximumPhysicalBytes\":{PHYSICAL},\"underlying\":{underlying}}}\n")).unwrap();
        let anchor = fs::symlink_metadata(image.join("fixed.dir")).unwrap();
        let platform = if cfg!(target_os = "macos") { "darwin" } else { "linux" };
        fs::write(image.join("image.json"), serde_json::json!({"version":1,"platform":platform,"dev":anchor.dev(),"ino":anchor.ino(),"size":anchor.size(),
            "filesystemBytes":FILESYSTEM,"maximumPhysicalBytes":PHYSICAL,"mountDirectory":serde_json::from_str::<serde_json::Value>(&underlying).unwrap()}).to_string()).unwrap();
        fs::write(image.join("m").join("graph.json"), serde_json::json!({"version":1,"allocation":ALLOCATION,"owner":"repository:graph-store","bytes":BYTES}).to_string()).unwrap();
        let journal = storage_definitions()["FundingInitializationProtocol"]["const"]["journalName"].as_str().unwrap().to_owned();
        let reserved = serde_json::json!({"type":"reserved","allocation":{"id":ALLOCATION,"owner":"repository:graph-store","kind":"artifact-publication","bytes":BYTES,"phase":"reserved"}});
        let committed = serde_json::json!({"type":"committed","id":ALLOCATION});
        fs::write(image.join("m").join(journal), format!("{reserved}\n{committed}\n")).unwrap();
        let keys = GraphStoreLeaseKeys::for_image(&image).unwrap();
        let attachment = DirectoryAttachment::observe(&image, FILESYSTEM, PHYSICAL, &|| false).unwrap();
        lease_namespace(&namespace, &[keys.image(), keys.mapping(), attachment.journal_resource()]);
        Fixture { home, image, namespace }
    }

    fn request(fixture: &Fixture) -> GraphStoreRequest<'_> {
        GraphStoreRequest { backend: GraphStoreBackend::Directory, image: &fixture.image, namespace: &fixture.namespace, filesystem_bytes: FILESYSTEM, capacity_bytes: PHYSICAL, artifact_bytes: BYTES }
    }

    fn read(fixture: &Fixture, custody: JournalCustody, budget: Duration, progress: &dyn Fn(&str)) -> Result<u64, GraphReservationError> {
        request(fixture).read_charge(Charge::Graph, custody, Instant::now() + budget, &|| false, progress, |store| Ok(store.allowance()))
    }

    #[test]
    fn a_reader_finishes_within_its_budget_while_a_writer_holds_the_journal() {
        let fixture = fixture("w");
        let attachment = DirectoryAttachment::observe(&fixture.image, FILESYSTEM, PHYSICAL, &|| false).unwrap();
        let writer = LeaseWriteTransaction::try_acquire(&fixture.namespace, attachment.journal_resource(), &|| false).unwrap();
        let (journal, far) = (attachment.journal_resource(), Duration::from_secs(3600));
        let touched = std::cell::RefCell::new(Vec::<String>::new());
        let snapshot = request(&fixture).read_document(Instant::now() + far, &|| false, &|detail| touched.borrow_mut().push(detail.to_owned()), |store| Ok(store.allowance()));
        let cases: serde_json::Value = serde_json::from_str(include_str!("document-custody.json")).unwrap();
        assert_eq!(if snapshot == Ok(BYTES) { "accepted" } else { "refused" }, cases["writer"]["result"].as_str().unwrap());
        assert_eq!(touched.borrow().iter().any(|detail| detail == journal), cases["writer"]["journal"].as_bool().unwrap());
        let stop = std::cell::Cell::new(false);
        let held = request(&fixture).read_charge(Charge::Graph, JournalCustody::Held, Instant::now() + far, &|| stop.get(), &|detail| if detail == journal { stop.set(true); }, |store| Ok(store.allowance()));
        assert_eq!(held, Err(GraphReservationError::Cancelled));
        assert!(stop.get());
        drop(writer);
        assert_eq!(read(&fixture, JournalCustody::Held, Duration::from_secs(5), &|_| ()), Ok(BYTES));
    }

    #[test]
    fn a_retired_allocation_refuses_the_snapshot_reader() {
        let fixture = fixture("r");
        let journal = fixture.image.join("m").join(storage_definitions()["FundingInitializationProtocol"]["const"]["journalName"].as_str().unwrap());
        let mut text = fs::read_to_string(&journal).unwrap();
        text.push_str(&format!("{}\n", serde_json::json!({"type":"retiring","id":ALLOCATION})));
        fs::write(&journal, text).unwrap();
        let cases: serde_json::Value = serde_json::from_str(include_str!("document-custody.json")).unwrap();
        let result = request(&fixture).read_document(Instant::now() + Duration::from_secs(5), &|| false, &|_| (), |store| Ok(store.allowance()));
        assert_eq!(if result == Err(GraphReservationError::Invalid) { "invalid" } else { "other" }, cases["retired"]["result"].as_str().unwrap());
    }

    fn rank(resource: &str) -> u64 {
        let policy: serde_json::Value = serde_json::from_str(POLICY).unwrap();
        policy["classes"].as_array().unwrap().iter()
            .find(|class| class["match"].as_array().unwrap().iter().any(|row| row["kind"] == "prefix" && resource.starts_with(row["value"].as_str().unwrap())))
            .unwrap_or_else(|| panic!("{resource}"))["rank"].as_u64().unwrap()
    }

    fn acquisitions(fixture: &Fixture, custody: JournalCustody) -> Vec<String> {
        let seen = std::cell::RefCell::new(Vec::<String>::new());
        read(fixture, custody, Duration::from_secs(5), &|detail| if detail.starts_with("native-") && seen.borrow().last().map(String::as_str) != Some(detail) { seen.borrow_mut().push(detail.to_owned()); }).unwrap();
        seen.into_inner()
    }

    #[test]
    fn the_acquisition_order_follows_the_lock_order_policy_and_a_snapshot_reader_never_takes_the_journal() {
        let fixture = fixture("o");
        let attachment = DirectoryAttachment::observe(&fixture.image, FILESYSTEM, PHYSICAL, &|| false).unwrap();
        let held = acquisitions(&fixture, JournalCustody::Held);
        let snapshot = acquisitions(&fixture, JournalCustody::Snapshot);
        let classes = |rows: &[String]| rows.iter().map(|row| row.split_once(':').unwrap().0.to_owned()).collect::<Vec<_>>();
        assert_eq!(classes(&held), ["native-fixed-image", "native-storage-mapping", "native-storage"]);
        assert_eq!(held[2], attachment.journal_resource());
        assert_eq!(classes(&snapshot), ["native-fixed-image", "native-storage-mapping"]);
        for rows in [&held, &snapshot] {
            let ranks: Vec<u64> = rows.iter().map(|row| rank(row)).collect();
            assert!(ranks.windows(2).all(|pair| pair[0] <= pair[1]), "{ranks:?}");
        }
    }

    #[test]
    fn a_detach_cannot_take_the_mapping_while_a_reader_runs_and_a_reader_cannot_run_during_a_detach() {
        let fixture = fixture("d");
        let keys = GraphStoreLeaseKeys::for_image(&fixture.image).unwrap();
        let exclusive = |resource: &str| LeaseWriteTransaction::try_acquire(&fixture.namespace, resource, &|| false);
        for custody in [JournalCustody::Snapshot, JournalCustody::Held] {
            let probed = request(&fixture).read_charge(Charge::Graph, custody, Instant::now() + Duration::from_secs(3600), &|| false, &|_| (), |_| Ok((exclusive(keys.mapping()).is_err(), exclusive(keys.image()).is_err()))).unwrap();
            assert_eq!(probed, (true, true));
        }
        let detach = exclusive(keys.mapping()).unwrap();
        let mapping = keys.mapping();
        let stop = std::cell::Cell::new(false);
        let blocked = request(&fixture).read_charge(Charge::Graph, JournalCustody::Snapshot, Instant::now() + Duration::from_secs(3600), &|| stop.get(), &|detail| if detail == mapping { stop.set(true); }, |_| Ok(()));
        assert_eq!(blocked, Err(GraphReservationError::Cancelled));
        assert!(stop.get());
        drop(detach);
        assert_eq!(read(&fixture, JournalCustody::Snapshot, Duration::from_secs(3600), &|_| ()), Ok(BYTES));
        assert!(exclusive(keys.mapping()).is_ok());
    }
}
