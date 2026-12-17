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
    assert!(matches!(identity.read_reservation(&root, &backing, capacity, bytes, Charge::Graph, &||false), Err(Unavailable(_))));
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
        assert!(matches!(attempt().unwrap_err(), Unavailable(_)));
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
    assert!(matches!(attempt().unwrap_err(), Unavailable(_)));
    fs::write(&receipt_file, &quote).unwrap();
    fs::write(&journal_file, vec![b'\n'; (CONTRACT.maximum + 1) as usize]).unwrap();
    assert!(matches!(attempt().unwrap_err(), Unavailable(_)));
    fs::write(&journal_file, &journal).unwrap();
    let fresh = attempt().unwrap();
    fs::write(&backing, [1;129]).unwrap();
    assert_eq!(fresh.recheck(&root,&backing,&||false), Err(Changed));
    fs::remove_dir_all(&home).unwrap();
}

const TARGET: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
const OTHERS: [&str; 2] = ["bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb", "cccccccccccccccccccccccccccccccc"];

fn reserved(id: &str, bytes: u64) -> String {
    let (owner, kind) = if id == TARGET { ("repository:graph-store", "artifact-publication") } else { ("tooling", "compiler-workspace") };
    serde_json::json!({"type":"reserved","allocation":{"id":id,"owner":owner,"kind":kind,"bytes":bytes,"phase":"reserved"}}).to_string()
}

fn step(kind: &str, id: &str) -> String { serde_json::json!({"type":kind,"id":id}).to_string() }

fn generated(seed: u64, target_bytes: u64) -> (Vec<String>, Vec<bool>) {
    let mut state = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
    let mut next = move |bound: u64| { state = state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407); (state >> 33) % bound };
    let ids = [TARGET, OTHERS[0], OTHERS[1]];
    let mut phase = [0u8; 3];
    let (mut lines, mut accepted) = (Vec::new(), Vec::new());
    for _ in 0..14 {
        let open: Vec<usize> = (0..3).filter(|index| phase[*index] < 4).collect();
        if open.is_empty() { break; }
        let index = open[next(open.len() as u64) as usize];
        lines.push(match phase[index] {
            0 => reserved(ids[index], if index == 0 { target_bytes } else { 1 << 20 }),
            1 => step("committed", ids[index]),
            2 => step("retiring", ids[index]),
            _ => step("retired", ids[index]),
        });
        phase[index] += 1;
        accepted.push(phase[0] == 2);
    }
    (lines, accepted)
}

#[test]
fn every_complete_line_prefix_of_a_journal_matches_the_independent_phase_oracle() {
    let corpus = corpus();
    let capacity = corpus["capacityBytes"].as_u64().unwrap();
    let bytes = corpus["artifactBytes"].as_u64().unwrap();
    let quote = corpus["receipt"].to_string();
    let mut seen = [0usize; 2];
    for seed in 0..300 {
        let (lines, accepted) = generated(seed, bytes);
        for (count, expected) in accepted.iter().enumerate() {
            let text = format!("{}\n", lines[..=count].join("\n"));
            let actual = project(quote.as_bytes(), text.as_bytes(), capacity, bytes, &|| false);
            match expected {
                true => assert_eq!(actual, Ok((TARGET.into(), count as u64 + 1)), "seed {seed} prefix {count}"),
                false => assert_eq!(actual, Err(Invalid), "seed {seed} prefix {count}"),
            }
            seen[*expected as usize] += 1;
        }
    }
    assert!(seen[0] > 100 && seen[1] > 100, "{seen:?}");
}

struct Home(std::path::PathBuf);

impl Home {
    fn new(name: &str) -> Self {
        let scratch = std::env::var_os("SEMIO_TEST_ARTIFACT_DIR").map(std::path::PathBuf::from).unwrap_or_else(std::env::temp_dir);
        let home = scratch.join(format!("{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&home);
        std::fs::create_dir_all(home.join("m")).unwrap();
        std::fs::write(home.join("fixed.img"), [1; 128]).unwrap();
        Self(home)
    }
    fn root(&self) -> std::path::PathBuf { self.0.join("m") }
    fn backing(&self) -> std::path::PathBuf { self.0.join("fixed.img") }
}

impl Drop for Home {
    fn drop(&mut self) { let _ = std::fs::remove_dir_all(&self.0); }
}

#[test]
fn the_lease_free_snapshot_is_the_complete_line_prefix_at_every_byte_cut() {
    use std::fs;
    let corpus = corpus();
    let capacity = corpus["capacityBytes"].as_u64().unwrap();
    let bytes = corpus["artifactBytes"].as_u64().unwrap();
    let quote = corpus["receipt"].to_string();
    let home = Home::new("snapshot-cut");
    let (root, backing) = (home.root(), home.backing());
    fs::write(root.join(Charge::Graph.receipt()), &quote).unwrap();
    let identity = StoreIdentity::observe(&root, &backing, &|| false).unwrap();
    let (lines, _) = generated(7, bytes);
    let full = format!("{}\n", lines.join("\n"));
    for cut in 0..=full.len() {
        let torn = &full.as_bytes()[..cut];
        fs::write(root.join(&CONTRACT.journal), torn).unwrap();
        let complete = torn.iter().rposition(|byte| *byte == b'\n').map_or(0, |last| last + 1);
        let expected = project(quote.as_bytes(), &torn[..complete], capacity, bytes, &|| false);
        let actual = identity.read_reservation_snapshot(&root, &backing, capacity, bytes, Charge::Graph, &|| false);
        assert_eq!(actual.map(|proof| (proof.allocation_id().to_owned(), proof.sequence())), expected, "cut {cut}");
    }
}

#[test]
fn a_journal_that_grows_during_the_read_keeps_an_unrelated_snapshot_and_fails_closed_for_the_target() {
    use std::fs;
    use std::io::Write;
    let corpus = corpus();
    let capacity = corpus["capacityBytes"].as_u64().unwrap();
    let bytes = corpus["artifactBytes"].as_u64().unwrap();
    let home = Home::new("snapshot-growth");
    let (root, backing) = (home.root(), home.backing());
    let journal = root.join(&CONTRACT.journal);
    fs::write(root.join(Charge::Graph.receipt()), corpus["receipt"].to_string()).unwrap();
    let base = format!("{}\n{}\n", reserved(TARGET, bytes), step("committed", TARGET));
    let identity = StoreIdentity::observe(&root, &backing, &|| false).unwrap();
    let read = |hook: &dyn Fn(usize)| {
        let steps = Cell::new(0);
        identity.read_reservation_snapshot(&root, &backing, capacity, bytes, Charge::Graph, &|| { hook(steps.get()); steps.set(steps.get() + 1); false })
    };
    let append = |line: String| { let mut file = fs::OpenOptions::new().append(true).open(&journal).unwrap(); file.write_all(line.as_bytes()).unwrap(); };
    fs::write(&journal, &base).unwrap();
    let total = Cell::new(0);
    read(&|index| total.set(index + 1)).unwrap();
    let total = total.get();
    assert!(total > 8);
    let (mut closed, mut kept) = (0, 0);
    for at in 0..total {
        fs::write(&journal, &base).unwrap();
        let other = Cell::new(false);
        let unrelated = read(&|index| if index == at && !other.replace(true) { append(format!("{}\n", reserved(OTHERS[0], 1 << 20))); });
        assert!(unrelated.is_ok(), "unrelated append at step {at}: {unrelated:?}");
        fs::write(&journal, &base).unwrap();
        let once = Cell::new(false);
        let retired = read(&|index| if index == at && !once.replace(true) { append(format!("{}\n", step("retiring", TARGET))); });
        match retired { Ok(_) => kept += 1, Err(Changed | Invalid) => closed += 1, Err(other) => panic!("step {at}: {other:?}") }
    }
    assert!(closed > 0 && kept > 0, "{closed} {kept}");
    fs::write(&journal, format!("{base}{}", &reserved(OTHERS[1], 1 << 20)[..20])).unwrap();
    let torn = identity.read_reservation_snapshot(&root, &backing, capacity, bytes, Charge::Graph, &|| false).unwrap();
    assert_eq!(torn.sequence(), 2);
}


#[test]
fn products_journal_accepts_only_exact_completed_state_release() {
    let cases: serde_json::Value = serde_json::from_str(include_str!("../../../../../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/📜️journal/🧪️tests/🔣️release.json")).unwrap();
    for case in cases.as_array().unwrap() {
        let checkpoint = serde_json::json!({"type":"checkpoint","state":case["state"]});
        let mut journal = Journal::default();
        journal.apply(&decode(&checkpoint.to_string(), CONTRACT.maximum as usize, &|| false).unwrap(), 1000, &|| false).unwrap();
        let event = decode(&case["event"].to_string(), CONTRACT.maximum as usize, &|| false).unwrap();
        let accepted = journal.apply(&event, 1000, &|| false).is_ok();
        assert_eq!(accepted, case["accepted"].as_bool().unwrap(), "{}", case["name"]);
        if accepted {
            assert_eq!(journal.sequence, 8);
            assert_eq!(journal.used, 900);
            assert!(journal.rows.get("aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa").is_none());
            assert!(journal.rows.get("bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb").is_some());
            let bytes = 33_554_432;
            let receipt = serde_json::json!({"version":1,"allocation":"bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb","owner":"repository:products-store","bytes":bytes});
            let mut product_checkpoint = checkpoint.clone();
            product_checkpoint["state"]["allocations"][1]["bytes"] = bytes.into();
            let stream = format!("{}\n{}\n", product_checkpoint, case["event"]);
            assert_eq!(project_charge(receipt.to_string().as_bytes(), stream.as_bytes(), bytes + 100, bytes, Charge::Products, &|| false), Ok(("bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb".into(), 8)));
            assert!(journal.apply(&event, 1000, &|| false).is_err());
        }
    }
}
