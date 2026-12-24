//! ⏱️ What one edit costs beside the model size, in milliseconds (median of 5), at 1,000, 10,000 and 50,000 elements. Run it optimised, alone on the machine:
//! `repo cargo test --release -p semio-s-artifact-bim-model-v1 --lib edit_cost -- --ignored --nocapture`.
//! The model is the reference model grown to storeys of 500 elements (478 walls on a 4 m grid, 22 windows), so a plan stays one storey however large the model is.
//! Columns: `clone` the snapshot; `compare` edited with previous (stops at the first difference), `equal` two equal snapshots (walks everything); `touched` = `touched_between`; `topology` both selection
//! domains; `status` = `chrome::facts` and the status line; `plan` the session brought up to the edit for one plan window (its compare, diff and snapshot clone included); `all` the same for every kind,
//! measured up to 10,000 elements only.

use std::collections::BTreeMap;
use std::hint::black_box;
use std::time::Instant;

use semio_plugin::ConfigView;
use semio_s_artifact_bim_model_bim::editor::bim::fixture::context::view;
use semio_s_artifact_bim_model_bim::editor::bim::fixture::support::demo;
use semio_s_artifact_bim_model_diff::standards::v1::subsets::any::schema::diff::touched_between;
use semio_s_artifact_bim_model_dispatch_context::editor::bim::chrome;
use semio_s_artifact_bim_model_inferences::standards::v1::subsets::any::schema::inferences::model_graph::{Demand, ModelInferenceSession};
use semio_s_artifact_bim_model_interaction::editor::bim::interaction::topology;
use semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::plan;
use semio_s_artifact_bim_model_schema::standards::v1::subsets::any::schema::snapshot::values::{Axis, Point2};
use semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::ModelSnapshot;
use semio_s_artifact_bim_model_tests::editor::bim::config::BimConfig;
use semio_ui_locale::Locale;

const PER_STOREY: usize = 500;
const ROWS: usize = 14;
const COLUMNS: usize = 16;
const SAMPLES: usize = 5;
const ALL_KINDS_LIMIT: usize = 10_000;
const EDITED_WALL: &str = "w-000-h-07-07";

fn line(from: (f64, f64), to: (f64, f64)) -> Axis {
    Axis::Line { start: Point2 { x: from.0, y: from.1 }, end: Point2 { x: to.0, y: to.1 } }
}

fn generated(elements: usize) -> ModelSnapshot {
    let mut snapshot = demo();
    let storey = snapshot.storeys["st-ground"].clone();
    let wall = snapshot.walls.values().next().expect("the reference model has a wall").clone();
    let window = snapshot.openings.values().next().expect("the reference model has an opening").clone();
    let (mut storeys, mut walls, mut openings) = (BTreeMap::new(), BTreeMap::new(), BTreeMap::new());
    for level in 0..elements.div_ceil(PER_STOREY) {
        let id = if level == 0 { "st-ground".to_string() } else { format!("st-{level:03}") };
        let mut row = storey.clone();
        row.level = level as i32;
        storeys.insert(id.clone(), row);
        let mut add = |name: String, axis: Axis| {
            let mut row = wall.clone();
            row.storey = id.clone();
            row.axis = axis;
            walls.insert(name, row);
        };
        for y in 0..=ROWS {
            for x in 0..COLUMNS {
                add(format!("w-{level:03}-h-{y:02}-{x:02}"), line((x as f64 * 4.0, y as f64 * 4.0), ((x + 1) as f64 * 4.0, y as f64 * 4.0)));
            }
        }
        for x in 0..=COLUMNS {
            for y in 0..ROWS {
                add(format!("w-{level:03}-v-{x:02}-{y:02}"), line((x as f64 * 4.0, y as f64 * 4.0), (x as f64 * 4.0, (y + 1) as f64 * 4.0)));
            }
        }
        for at in 0..PER_STOREY - (ROWS + 1) * COLUMNS - (COLUMNS + 1) * ROWS {
            let mut row = window.clone();
            row.host = format!("w-{level:03}-h-{:02}-{:02}", at % ROWS, (at * 3) % COLUMNS);
            row.offset = 1.5;
            openings.insert(format!("o-{level:03}-{at:02}"), row);
        }
    }
    snapshot.storeys = storeys.into_iter().collect();
    snapshot.walls = walls.into_iter().collect();
    snapshot.openings = openings.into_iter().collect();
    snapshot.wall_sweeps.cold_clear();
    snapshot.curtain_walls.cold_clear();
    snapshot.spaces.cold_clear();
    snapshot.columns.cold_clear();
    snapshot.beams.cold_clear();
    snapshot.slabs.cold_clear();
    snapshot.stairs.cold_clear();
    snapshot.railings.cold_clear();
    snapshot.roofs.cold_clear();
    snapshot
}

fn edits(base: &ModelSnapshot) -> [(&'static str, ModelSnapshot); 3] {
    let mut moved = base.clone();
    moved.walls.get_mut(EDITED_WALL).expect("the edited wall").axis = line((28.0, 28.5), (32.0, 28.5));
    let mut set = base.clone();
    set.walls.get_mut(EDITED_WALL).expect("the edited wall").base_offset += 0.1;
    let mut created = base.clone();
    let material = created.materials.values().next().expect("the reference model has a material").clone();
    created.materials.cold_insert("m-edit-cost".to_string(), material);
    [("move a wall", moved), ("set a property", set), ("create a material", created)]
}

fn milliseconds(mut run: impl FnMut()) -> f64 {
    let mut samples: Vec<f64> = (0..SAMPLES)
        .map(|_| {
            let start = Instant::now();
            run();
            start.elapsed().as_secs_f64() * 1e3
        })
        .collect();
    samples.sort_by(f64::total_cmp);
    samples[SAMPLES / 2]
}

/// ⏱️ The median time of bringing a session settled at `base` to `edited`; the way back is not timed.
fn brought_up(session: &mut ModelInferenceSession, base: &ModelSnapshot, edited: &ModelSnapshot, demand: &Demand) -> f64 {
    let mut samples: Vec<f64> = (0..SAMPLES)
        .map(|_| {
            let start = Instant::now();
            assert!(session.try_toward(None, edited, demand, usize::MAX).expect("infers"));
            let taken = start.elapsed().as_secs_f64() * 1e3;
            assert!(session.try_toward(None, base, demand, usize::MAX).expect("infers"));
            taken
        })
        .collect();
    samples.sort_by(f64::total_cmp);
    samples[SAMPLES / 2]
}

#[test]
#[ignore = "release measurement"]
fn edit_cost_by_model_size() {
    let config = BimConfig::default();
    let cfg = ConfigView { snapshot: &config, window: None };
    let seen = view(Locale::En, &[("plan-1", plan::WINDOW_KIND_ID)], Some("plan-1"));
    let demand = Demand::plan("", "st-ground");
    println!("| elements | edit | clone | compare | equal | touched | topology | status | plan | all |");
    println!("|---:|---|---:|---:|---:|---:|---:|---:|---:|---:|");
    for elements in [1_000, 10_000, 50_000] {
        let base = generated(elements);
        assert_eq!(base.walls.len() + base.openings.len(), elements);
        let twin = base.clone();
        let mut shown = ModelInferenceSession::new();
        let start = Instant::now();
        assert!(shown.try_toward(None, &base, &demand, usize::MAX).expect("infers"));
        let first = start.elapsed().as_secs_f64() * 1e3;
        let mut every = (elements <= ALL_KINDS_LIMIT).then(|| {
            let mut session = ModelInferenceSession::new();
            session.sync(&base);
            session
        });
        for (name, edited) in edits(&base) {
            let clone = milliseconds(|| drop(black_box(edited.clone())));
            let compare = milliseconds(|| assert!(black_box(&edited) != black_box(&base)));
            let equal = milliseconds(|| assert!(black_box(&twin) == black_box(&base)));
            let touched = milliseconds(|| drop(black_box(touched_between(&base, &edited))));
            let domains = milliseconds(|| drop(black_box(topology(&edited))));
            let status = milliseconds(|| {
                let facts = chrome::facts(&edited, &cfg, &seen);
                drop(black_box(chrome::status(&edited, &seen, Some("st-ground"), 1, 0)));
                black_box(&facts);
            });
            let planned = brought_up(&mut shown, &base, &edited, &demand);
            let all = every.as_mut().map_or("-".to_string(), |session| {
                let start = Instant::now();
                session.sync(&edited);
                let taken = start.elapsed().as_secs_f64() * 1e3;
                session.sync(&base);
                format!("{taken:.2}")
            });
            println!("| {elements} | {name} | {clone:.2} | {compare:.2} | {equal:.2} | {touched:.2} | {domains:.2} | {status:.2} | {planned:.2} | {all} |");
        }
        println!("| {elements} | first plan run | | | | | | | {first:.2} | |");
    }
}
