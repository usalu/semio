//! 📊️ Attributes every unit of a whole GIS Map document load to the load phase, hydration phase and replacement state that spent it.

#![allow(unused_imports, unused_qualifications)]
extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;

#[path = "../🔬️unit/context.rs"]
pub mod context;
mod unit_tests { pub use crate::context; }

use semio_plugin::artifact_app_laws::{admit_document_archive_load, fixture_identity, settle_document_archive_load_observed, LAW_DOCUMENT_LOAD_OPERATION};
use semio_plugin::PluginApp;
use semio_s_artifact_gis_gismap_gis2d::standards::v1::subsets::any::io::text::snapshot::{default_document, empty_gis_map_snapshot};
use semio_s_artifact_gis_gismap_gis2d::standards::v1::subsets::any::schema::mutations::GisMapMutation;
use semio_s_artifact_gis_gismap_gis2d::{GisMapSnapshot, GIS_MAP_SCHEMA};
use std::collections::BTreeMap;

const TERMS: [&str; 6] = ["settled", "fold", "stage", "members", "decoded", "hydration"];

/// 🧮️ Units per term, host polls and original Work of one phase key.
#[derive(Clone, Copy, Default)]
struct Spent {
    units: [u64; 6],
    turns: u64,
    work: u128,
}

#[semio_framework_async_macros::async_test]
async fn every_unit_of_a_document_load_belongs_to_one_phase() {
    let law: serde_json::Value = serde_json::from_str(include_str!("🔣️.json")).expect("load-unit fixture");
    for case in law["cases"].as_array().expect("cases") {
        let snapshot = match case["document"].as_str().expect("document") {
            "empty" => empty_gis_map_snapshot(),
            _ => default_document(),
        };
        measure(case["id"].as_str().expect("id"), snapshot).await;
    }
}

/// 📏️ Loads `snapshot` into a registered GIS2D app and prints where its units went.
async fn measure(id: &str, snapshot: GisMapSnapshot) {
    let envelope = store::os_store::document_materialize::create_document_envelope::<GisMapSnapshot, GisMapMutation>(GIS_MAP_SCHEMA, "gis-load-units", snapshot, None, &::semio_os_kernel::os_vcs::io::binary::genesis::ArtifactPackGenesisProducer);
    let files = store::os_store::text_format::print_document_pack(&envelope).await.expect("print document pack");
    envelope.retire_unadopted();
    let mut app = context::app().await;
    let archive = PluginApp::document_load_archive(&app.0, &files).expect("archive");
    admit_document_archive_load(&mut app.0, LAW_DOCUMENT_LOAD_OPERATION, archive, app.1.cx()).expect("admit archive");
    let mut ledger = BTreeMap::<String, Spent>::new();
    let mut previous = [0u64; 6];
    let mut key = "admitted".to_string();
    let measure = settle_document_archive_load_observed(&mut app.0, LAW_DOCUMENT_LOAD_OPERATION, &mut fixture_identity(), app.1.cx(), |app, _, work| {
        let load = app.ingest.document_archive_loads.get(LAW_DOCUMENT_LOAD_OPERATION).expect("load remains owned until acknowledgement");
        let job = load.replacement.and_then(|handle| app.ingest.store_replacement_jobs.get(handle.operation.0));
        let terms = [load.completed, load.fold.0, load.stage, load.members_done, load.replacement_decoded.max(job.map_or(0, |job| job.decoded)), load.hydration_sequence()];
        let spent = ledger.entry(key.clone()).or_default();
        for index in 0..terms.len() {
            spent.units[index] += terms[index].checked_sub(previous[index]).unwrap_or_else(|| panic!("term {} fell during {key}", TERMS[index]));
        }
        spent.turns += 1;
        spent.work += work;
        previous = terms;
        let hydration = load.hydration.as_ref().map(|hydration| hydration.diagnostic()).and_then(|line| line.split("phase=").nth(1).and_then(|tail| tail.split_whitespace().next()).map(str::to_string));
        key = format!("{:?} | {} | {}", load.phase, hydration.unwrap_or_else(|| "-".into()), job.map_or_else(|| "-".to_string(), |job| format!("{:?}", job.state)));
    })
    .await
    .unwrap_or_else(|failure| panic!("{id} loads: {failure:?}"));
    context::close(&mut app);
    let attributed: u64 = ledger.values().flat_map(|spent| spent.units).sum();
    println!("LOAD {id} pack={} spr={} turns={} completed={} total={} attributed={attributed}", files.pack.len(), files.spr.len(), measure.polls, measure.completed, measure.total);
    let mut rows: Vec<_> = ledger.into_iter().collect();
    rows.sort_by_key(|(_, spent)| std::cmp::Reverse(spent.units.iter().sum::<u64>()));
    for (key, spent) in rows {
        let terms: Vec<String> = TERMS.iter().zip(spent.units).filter(|(_, units)| *units != 0).map(|(term, units)| format!("{term}={units}")).collect();
        println!("LOAD {id} units={} turns={} work={} [{key}] {}", spent.units.iter().sum::<u64>(), spent.turns, spent.work, terms.join(" "));
    }
    assert_eq!(measure.completed, measure.total, "{id}: a ready load did all its work");
    assert_eq!(attributed, measure.completed, "{id}: every unit belongs to one phase");
}
