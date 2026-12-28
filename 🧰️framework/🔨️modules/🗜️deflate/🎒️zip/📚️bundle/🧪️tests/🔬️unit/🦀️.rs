//! 🧪️ Bundles against the cases the TypeScript twin reads, read back with the `zip` crate.
use super::*;
use std::io::Read;

fn corpus() -> serde_json::Value {
    serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).unwrap()
}

fn bundle(files: &[(&str, &[u8])], maximum: usize) -> Vec<u8> {
    let (mut writer, mut output) = (BundleWriter::new(), Vec::new());
    for (name, data) in files {
        loop {
            let before = output.len();
            let done = writer.entry(name, data.len(), |at| &data[at..data.len().min(at + 700)], &mut output, maximum).unwrap();
            assert!(output.len() - before < maximum.max(1) + 4096);
            if done {
                break;
            }
        }
    }
    while !writer.finish(&mut output, maximum).unwrap() {}
    output
}

#[test]
fn stored_entries_in_order_with_the_exact_size() {
    for row in corpus()["cases"].as_array().unwrap() {
        let files: Vec<(&str, &[u8])> = row["files"].as_array().unwrap().iter().map(|file| (file["name"].as_str().unwrap(), file["text"].as_str().unwrap().as_bytes())).collect();
        let mut budget = BundleBudget::default();
        for (name, data) in &files {
            budget.admit(name.len(), data.len(), usize::MAX).unwrap();
        }
        let archive = bundle(&files, 1);
        assert_eq!(archive.len() as u64, row["archiveBytes"].as_u64().unwrap());
        assert_eq!(budget.archive_bytes(), archive.len());
        assert_eq!(bundle(&files, 65_536), archive);
        assert_eq!(bundle(&files, 0), archive);
        let mut reader = zip::ZipArchive::new(std::io::Cursor::new(&archive)).unwrap();
        assert_eq!(reader.len(), files.len());
        for (index, (name, data)) in files.iter().enumerate() {
            let mut entry = reader.by_index(index).unwrap();
            assert_eq!(entry.name(), *name);
            assert_eq!(entry.compression(), zip::CompressionMethod::Stored);
            let mut bytes = Vec::new();
            entry.read_to_end(&mut bytes).unwrap();
            assert_eq!(bytes, *data);
        }
    }
}

#[test]
fn unique_names_and_the_size_budget() {
    let corpus = corpus();
    for row in corpus["names"].as_array().unwrap() {
        let taken: Vec<&str> = row["taken"].as_array().unwrap().iter().map(|name| name.as_str().unwrap()).collect();
        let unique = unique_name(row["name"].as_str().unwrap(), |candidate| taken.contains(&candidate)).ok();
        assert_eq!(unique.as_deref(), row["unique"].as_str(), "{row}");
    }
    for row in corpus["budget"].as_array().unwrap() {
        let mut budget = BundleBudget::default();
        for file in row["files"].as_array().unwrap() {
            let admitted = budget.admit(file["nameBytes"].as_u64().unwrap() as usize, file["dataBytes"].as_u64().unwrap() as usize, row["maximum"].as_u64().unwrap() as usize);
            let code = admitted.err().map(|refusal| format!("{refusal:?}").to_ascii_lowercase());
            assert_eq!(code.as_deref(), file["refusal"].as_str(), "{row}");
        }
    }
}

#[test]
fn a_full_bundle_refuses_one_more_file() {
    let row = &corpus()["count"];
    let number = |key: &str| row[key].as_u64().unwrap() as usize;
    let mut budget = BundleBudget::default();
    for _ in 0..number("admitted") {
        budget.admit(number("nameBytes"), number("dataBytes"), number("maximum")).unwrap();
    }
    assert_eq!(budget.admit(number("nameBytes"), number("dataBytes"), number("maximum")), Err(BundleRefusal::Count));
}
