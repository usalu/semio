//! 🎓️ Reproduces the original PDF Save planner with each thesis edit independently.

use semio_framework_value::DslValue;
use semio_s_artifact_stdio_pdf_native_save::graph::PinnedPdfGraph;
use semio_s_artifact_stdio_pdf_native_save::standards;
use standards::v1_7::subsets::base::{io::{import::decode_pdf, mutation_bridge::apply_pdf_mutation}, schema::snapshot::PdfSnapshot};
use semio_s_artifact_stdio_pdf_page_editor::page::{apply_payload, edit_from_action};
use std::sync::Arc;

#[cfg(not(graft_trace))]
use semio_s_artifact_stdio_pdf_native_save::increment::*;
#[cfg(graft_trace)]
use semio_s_artifact_stdio_pdf_native_save::{classic_graph_quote, graph, original_tail};
#[cfg(graft_trace)]
#[path = "🗑️generated/thesis-graft-increment.rs"]
mod diagnostic_increment;
#[cfg(graft_trace)]
use diagnostic_increment::*;

fn insert_text(snapshot: &mut PdfSnapshot) {
    let number = DslValue::float;
    let args = DslValue::object([
        ("page".into(), number(1.0)), ("x".into(), number(72.0)), ("y".into(), number(700.0)),
        ("height".into(), number(12.0)), ("text".into(), DslValue::String("Hello".into())),
    ]);
    let edit = edit_from_action("insert-text", Some(&args)).unwrap();
    for mutation in apply_payload(snapshot, &edit.action, &edit.payload).unwrap() {
        apply_pdf_mutation(snapshot, &mutation);
    }
}

fn inspect(name: &str, snapshot: &PdfSnapshot, base: OriginalBase) {
    let revision = [42; 32];
    let graph = PinnedPdfGraph::retained_candidate(snapshot, revision).unwrap();
    let mut plan = IncrementPlan::new(base);
    for turn in 0..4096 {
        let loan = graph.loan(snapshot, revision).unwrap();
        let room = IncrementRoom { copy: 524_288, capacity: 16_777_216 };
        match plan.step(loan, snapshot, room) {
            Ok(result) if result.ready => {
                println!("{name}: ready after {turn} turns, {} appended rows", plan.rows().len());
                return;
            }
            Ok(_) => {}
            Err(reason) => {
                println!("{name}: refused on turn {turn}: {reason:?}");
                return;
            }
        }
    }
    println!("{name}: the planner exceeded 4096 turns");
}

fn main() {
    let bytes = Arc::new(std::fs::read(std::env::args_os().nth(1).expect("path to the thesis PDF")).unwrap());
    let mut snapshot = decode_pdf(&bytes).unwrap();
    let base = OriginalBase { source: bytes, objects: objects_digest(&snapshot.objects) };
    println!("{} pages, {} retained objects", snapshot.pages.len(), snapshot.objects.len());
    inspect("original", &snapshot, base.clone());
    let original_info = snapshot.info.clone();
    snapshot.info.title = Some("Edited bachelor thesis".into());
    inspect("title only", &snapshot, base.clone());
    insert_text(&mut snapshot);
    inspect("title and text", &snapshot, base.clone());
    snapshot.info = original_info;
    inspect("text only", &snapshot, base);
}
