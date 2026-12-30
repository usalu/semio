//! 🧪️ The optimised copy against the neutral cases of `🧪️optimise.json`. `SEMIO_PDF_OPTIMISE_OUT` names a directory for the copies, judged there by `🔮️oracle.py`.

use super::*;
use crate::standards::v1_7::subsets::base::io::import::{decode_pdf_with_password, original_custody};
use crate::standards::v1_7::subsets::base::schema::snapshot::signature;

fn file(name: &str) -> &'static [u8] {
    match name {
        "📄️bloated.pdf" => include_bytes!("📄️bloated.pdf"),
        "🔏️signed.pdf" => include_bytes!("🔏️signed.pdf"),
        "🔐️protected.pdf" => include_bytes!("🔐️protected.pdf"),
        other => panic!("unknown fixture {other}"),
    }
}

fn open(bytes: &[u8], password: &str) -> PdfSnapshot {
    let snapshot = decode_pdf_with_password(bytes, password).expect("the file opens");
    original_custody::retain_file(bytes, &snapshot.objects);
    snapshot
}

fn streams<'a>(snapshot: &'a PdfSnapshot, subtype: &'a str) -> impl Iterator<Item = &'a PdfIndirectObject> {
    snapshot.objects.iter().filter(move |object| matches!(&object.value, PdfObject::Stream { dict, .. } if dict.iter().any(|entry| entry.key == "Subtype" && entry.value.as_name() == Some(subtype))))
}

#[test]
fn every_case_gets_a_smaller_copy_that_keeps_the_document() {
    let cases: serde_json::Value = serde_json::from_str(include_str!("🧪️optimise.json")).unwrap();
    for case in cases["cases"].as_array().unwrap() {
        let (name, password) = (case["file"].as_str().unwrap(), case["password"].as_str().unwrap());
        let source = file(name);
        let snapshot = open(source, password);
        let held = snapshot.clone();
        let optimised = optimise_pdf(&snapshot).unwrap();
        assert_eq!(snapshot, held, "{name}: the open document is untouched");
        assert_eq!(optimised.before, source.len(), "{name}: the size compared with is the opened file");
        assert!(optimised.smaller(), "{name}: {} -> {}", optimised.before, optimised.bytes.len());
        assert_eq!(optimised.signed, case["signed"].as_bool().unwrap(), "{name}");
        if let Ok(directory) = std::env::var("SEMIO_PDF_OPTIMISE_OUT") {
            std::fs::write(std::path::Path::new(&directory).join(name), &optimised.bytes).unwrap();
        }
        assert_eq!(decode_pdf_with_password(&optimised.bytes, "").is_ok(), password.is_empty(), "{name}: protection is kept");
        let copy = open(&optimised.bytes, password);
        assert!(signature::inspect(&copy.objects).is_none(), "{name}: no broken signature travels");
        assert_eq!(copy.pages.len() as u64, case["pages"].as_u64().unwrap(), "{name}");
        assert_eq!(copy.outlines.len() as u64, case["outlines"].as_u64().unwrap(), "{name}");
        assert_eq!(copy.embedded_files, snapshot.embedded_files, "{name}");
        assert_eq!(copy.embedded_files.len() as u64, case["attachments"].as_u64().unwrap(), "{name}");
        let annotations: Vec<u64> = copy.pages.iter().map(|page| page.annotations.len() as u64).collect();
        assert_eq!(annotations, case["annotations"].as_array().unwrap().iter().filter_map(serde_json::Value::as_u64).collect::<Vec<_>>(), "{name}");
        assert_eq!(streams(&snapshot, "Image").count(), 2, "{name}");
        assert_eq!(streams(&copy, "Image").count(), 1, "{name}: identical images are one object");
        assert_eq!(streams(&copy, "Form").count(), 2, "{name}: the shared stamp and the field appearance");
    }
}

#[test]
fn a_copy_of_the_copy_is_not_delivered() {
    let snapshot = open(file("📄️bloated.pdf"), "");
    let first = optimise_pdf(&snapshot).unwrap();
    let again = optimise_pdf(&open(&first.bytes, "")).unwrap();
    assert_eq!(again.before, first.bytes.len());
    assert!(!again.smaller(), "{} -> {}", again.before, again.bytes.len());
}

#[test]
fn an_edited_document_is_compared_with_its_own_plain_rewrite() {
    let mut snapshot = open(file("📄️bloated.pdf"), "");
    snapshot.language = Some("de-CH".into());
    let optimised = optimise_pdf(&snapshot).unwrap();
    assert_ne!(optimised.before, file("📄️bloated.pdf").len());
    assert!(optimised.smaller());
    assert_eq!(open(&optimised.bytes, "").language.as_deref(), Some("de-CH"));
}

#[test]
fn work_is_paced_and_can_be_dropped_midway() {
    let snapshot = open(file("📄️bloated.pdf"), "");
    let held = snapshot.clone();
    let mut work = Optimisation::new(&snapshot).unwrap();
    let mut stages = vec![work.stage()];
    while work.step(&snapshot).unwrap().is_none() {
        stages.push(work.stage());
    }
    stages.dedup();
    assert!(stages.windows(2).count() >= 4, "{stages:?}");
    let mut cancelled = Optimisation::new(&snapshot).unwrap();
    assert!(cancelled.step(&snapshot).unwrap().is_none());
    drop(cancelled);
    assert_eq!(snapshot, held);
}
