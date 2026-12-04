use super::*;

#[test]
fn mounted_receiver_uses_exact_lease_number_order() {
    let identity = StoreIdentity { root: (456, 2), backing: (78, 123), backing_bytes: 987_654_321 };
    assert_eq!(identity.mounted_journal_resource().unwrap(), "native-storage:[78,123,987654321,456]");
    assert_eq!(StoreIdentity { root: (78, 2), ..identity }.mounted_journal_resource(), Err(StoreIdentityError::Unavailable));
    assert_eq!(StoreIdentity { backing_bytes: 1 << 53, ..identity }.mounted_journal_resource(), Err(StoreIdentityError::Unavailable));
}

fn corpus() -> serde_json::Value { serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap() }

fn records(corpus: &serde_json::Value, row: &serde_json::Value) -> (String, String) {
    let quote = row.get("receipt").unwrap_or(&corpus["receipt"]).to_string();
    let mut journal = row["events"].as_array().unwrap().iter().map(ToString::to_string).collect::<Vec<_>>().join("\n");
    journal.push_str(row["trailer"].as_str().unwrap_or("\n"));
    (quote, journal)
}

#[test]
fn products_receipt_requires_its_own_physical_owner_and_stays_live() {
    use std::fs;
    let corpus = corpus();
    let (quote, journal) = records(&corpus, &corpus["cases"][0]);
    let quote = quote.replace("repository:graph-store", "repository:products-store");
    let journal = journal.replace("repository:graph-store", "repository:products-store");
    let capacity = corpus["capacityBytes"].as_u64().unwrap();
    let bytes = corpus["artifactBytes"].as_u64().unwrap();
    let scratch = std::env::var_os("SEMIO_TEST_ARTIFACT_DIR").map(std::path::PathBuf::from).unwrap_or_else(std::env::temp_dir);
    let home = scratch.join(format!("products-charge-{}", std::process::id()));
    let root = home.join("m");
    let backing = home.join("fixed.img");
    fs::create_dir_all(&root).unwrap();
    fs::write(&backing, [1;128]).unwrap();
    fs::write(root.join("products.json"), &quote).unwrap();
    fs::write(root.join(&CONTRACT.journal), &journal).unwrap();
    let identity = StoreIdentity::observe(&root, &backing, &||false).unwrap();
    let proof = identity.read_reservation(&root, &backing, capacity, bytes, Charge::Products, &||false).unwrap();
    assert_eq!(proof.bytes(), bytes);
    assert!(matches!(identity.read_reservation(&root, &backing, capacity, bytes - 1, Charge::Products, &||false), Err(Invalid)));
    assert!(matches!(identity.read_reservation(&root, &backing, capacity, bytes, Charge::Graph, &||false), Err(Unavailable)));
    fs::rename(root.join("products.json"), root.join("old.json")).unwrap();
    fs::write(root.join("products.json"), quote.replace("repository:products-store", "repository:graph-store")).unwrap();
    assert_eq!(proof.recheck(&root, &backing, &||false), Err(Changed));
    assert!(matches!(identity.read_reservation(&root, &backing, capacity, bytes, Charge::Products, &||false), Err(Invalid)));
    fs::remove_dir_all(home).unwrap();
}

#[test]
fn recovered_graph_reservation_matches_the_retained_and_sqlite_corpus() {
    let corpus = corpus();
    let capacity = corpus["capacityBytes"].as_u64().unwrap();
    for row in corpus["cases"].as_array().unwrap() {
        let bytes = row["artifactBytes"].as_u64().unwrap_or_else(|| corpus["artifactBytes"].as_u64().unwrap());
        let (quote, journal) = records(&corpus, row);
        let actual = project(quote.as_bytes(),journal.as_bytes(),capacity,bytes,&||false);
        match row["native"].as_str().unwrap() {
            "current" => assert_eq!(actual, Ok((corpus["receipt"]["allocation"].as_str().unwrap().into(), row["sequence"].as_u64().unwrap())), "{row}"),
            "invalid" => assert_eq!(actual, Err(Invalid), "{row}"),
            "unsupported" => assert_eq!(actual, Err(Unsupported), "{row}"),
            other => panic!("unknown recovery expectation {other}"),
        }
    }
}

#[test]
fn physical_records_require_original_single_links_and_interruptible_projection() {
    use std::fs;
    let corpus = corpus();
    let capacity = corpus["capacityBytes"].as_u64().unwrap();
    let bytes = corpus["artifactBytes"].as_u64().unwrap();
    let (quote, journal) = records(&corpus, &corpus["cases"][0]);
    let scratch = std::env::var_os("SEMIO_TEST_ARTIFACT_DIR").map(std::path::PathBuf::from).unwrap_or_else(std::env::temp_dir);
    let home = scratch.join(format!("graph-charge-{}",std::process::id()));
    let root = home.join("m");
    let backing = home.join("fixed.img");
    fs::create_dir_all(&root).unwrap();
    fs::write(&backing, [1;128]).unwrap();
    let identity = StoreIdentity::observe(&root, &backing, &||false).unwrap();
    let receipt_file = root.join(Charge::Graph.receipt());
    let journal_file = root.join(&CONTRACT.journal);
    fs::write(&receipt_file, &quote).unwrap();
    fs::write(&journal_file, &journal).unwrap();
    let attempt = || identity.read_graph_reservation(&root, &backing, capacity, bytes, &||false);
    let accepted = attempt().unwrap();
    assert_eq!((accepted.allocation_id(), accepted.bytes(), accepted.sequence()),
        (corpus["receipt"]["allocation"].as_str().unwrap(), bytes, 2));
    accepted.recheck(&root,&backing,&||false).unwrap();

    let alias = root.join("alias");
    for path in [&receipt_file, &journal_file] {
        fs::hard_link(path, &alias).unwrap();
        assert_eq!(attempt().unwrap_err(), Unavailable);
        fs::remove_file(&alias).unwrap();
    }
    let fresh = attempt().unwrap();
    fs::rename(&journal_file, &alias).unwrap();
    fs::write(&journal_file, &journal).unwrap();
    assert_eq!(fresh.recheck(&root,&backing,&||false), Err(Changed));
    fs::remove_file(&alias).unwrap();
    let fresh = attempt().unwrap();
    fs::rename(&receipt_file, &alias).unwrap();
    fs::write(&receipt_file, &quote).unwrap();
    assert_eq!(fresh.recheck(&root,&backing,&||false), Err(Changed));
    fs::remove_file(&alias).unwrap();

    let steps = Cell::new(0);
    let changed = identity.read_graph_reservation(&root,&backing,capacity,bytes,&|| {
        let step = steps.get();
        steps.set(step + 1);
        if step == 48 {
            fs::rename(&receipt_file, &alias).unwrap();
            fs::write(&receipt_file, &quote).unwrap();
        }
        false
    });
    assert!(steps.get() > 48);
    assert_eq!(changed.unwrap_err(), Changed);
    fs::remove_file(&alias).unwrap();
    let cancelled = Cell::new(0);
    assert_eq!(identity.read_graph_reservation(&root,&backing,capacity,bytes,&|| {
        let step = cancelled.get();
        cancelled.set(step + 1);
        step == 48
    }).unwrap_err(), Cancelled);
    assert!(cancelled.get() > 48);

    fs::write(&receipt_file, vec![b' '; (RECEIPT_LIMIT + 1) as usize]).unwrap();
    assert_eq!(attempt().unwrap_err(), Unavailable);
    fs::write(&receipt_file, &quote).unwrap();
    fs::write(&journal_file, vec![b'\n'; (CONTRACT.maximum + 1) as usize]).unwrap();
    assert_eq!(attempt().unwrap_err(), Unavailable);
    fs::write(&journal_file, &journal).unwrap();
    let fresh = attempt().unwrap();
    fs::write(&backing, [1;129]).unwrap();
    assert_eq!(fresh.recheck(&root,&backing,&||false), Err(Changed));
    fs::remove_dir_all(&home).unwrap();
}
