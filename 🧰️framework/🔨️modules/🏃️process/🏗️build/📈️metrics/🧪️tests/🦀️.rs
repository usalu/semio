//! 🧪️ The Rust reader reads the golden ring files written by the TypeScript writer into the series checked in as `🧫️fixtures/🏅️golden/series.tsv`, which the TypeScript reader and the Python oracle reproduce too.

use semio_framework_process_metrics::{read_available_series, read_series, MetricsError, Point, Series};
use std::{
    fs::{self, OpenOptions},
    io::{Seek, SeekFrom, Write},
    path::{Path, PathBuf},
};

fn golden() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../🧪️tests/🧫️fixtures/🏅️golden")
}

fn queries() -> Vec<(String, u64, u64)> {
    fs::read_to_string(golden().join("queries.tsv"))
        .expect("queries")
        .lines()
        .map(|row| {
            let cells: Vec<&str> = row.split('\t').collect();
            (cells[0].to_owned(), cells[1].parse().expect("from"), cells[2].parse().expect("to"))
        })
        .collect()
}

fn expected() -> Vec<(String, Vec<(String, Point)>)> {
    let mut out: Vec<(String, Vec<(String, Point)>)> = Vec::new();
    for line in fs::read_to_string(golden().join("series.tsv")).expect("series").lines() {
        if let Some(name) = line.strip_prefix("# ") {
            out.push((name.to_owned(), Vec::new()));
            continue;
        }
        let cells: Vec<&str> = line.split('\t').collect();
        let point = Point {
            start: cells[1].parse().expect("start"),
            width: cells[2].parse().expect("width"),
            tier: cells[3].parse().expect("tier"),
            count: cells[4].parse().expect("count"),
            min: cells[5].parse().expect("min"),
            max: cells[6].parse().expect("max"),
            sum: cells[7].parse().expect("sum"),
            last: cells[8].parse().expect("last"),
            partial: cells[9] == "1",
        };
        out.last_mut().expect("block").1.push((cells[0].to_owned(), point));
    }
    out
}

fn flatten(series: &Series) -> Vec<(String, Point)> {
    series.metrics.iter().flat_map(|(id, points)| points.iter().map(move |point| (id.clone(), point.clone()))).collect()
}

fn copy_golden(name: &str) -> PathBuf {
    let target = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("metrics-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&target);
    fs::create_dir_all(&target).expect("target");
    for tier in 0..3 {
        fs::copy(golden().join(format!("t{tier}.ring")), target.join(format!("t{tier}.ring"))).expect("copy");
    }
    target
}

fn write_sparse_ring(folder: &Path, ids: &[String], width: u64, buckets: u64, head: u64, points: &[(u64, usize, f64)]) {
    fs::create_dir_all(folder).unwrap();
    let mut file = fs::File::create(folder.join("t0.ring")).unwrap();
    let ids_text = ids.join("\n");
    let offset = 64 + ids_text.len() as u64;
    let stride = 16 + 36 * ids.len() as u64;
    let mut header = [0u8; 64];
    header[..4].copy_from_slice(b"SMRG");
    header[4..6].copy_from_slice(&1u16.to_le_bytes());
    for (field, number) in [(8, width), (12, buckets), (16, ids.len() as u64), (20, ids_text.len() as u64), (24, stride), (28, offset)] {
        header[field..field+4].copy_from_slice(&(number as u32).to_le_bytes());
    }
    header[40..48].copy_from_slice(&head.to_le_bytes());
    file.write_all(&header).unwrap();
    file.write_all(ids_text.as_bytes()).unwrap();
    file.set_len(offset + stride * buckets).unwrap();
    for &(timestamp, column, value) in points {
        let start = offset + timestamp / width % buckets * stride;
        file.seek(SeekFrom::Start(start)).unwrap();
        file.write_all(&timestamp.to_le_bytes()).unwrap();
        file.seek(SeekFrom::Current(36 * column as i64)).unwrap();
        file.write_all(&1u32.to_le_bytes()).unwrap();
        for _ in 0..4 { file.write_all(&value.to_le_bytes()).unwrap(); }
        file.seek(SeekFrom::Start(start + stride - 8)).unwrap();
        file.write_all(&timestamp.to_le_bytes()).unwrap();
    }
}

fn sparse_case(name: &str) -> Vec<u64> {
    fs::read_to_string(golden().join(name)).unwrap().lines().nth(1).unwrap()
        .split('\t').map(|word| word.parse().unwrap()).collect()
}

#[test]
fn an_observed_tier_listing_opens_exactly_the_names_in_that_census() {
    use semio_framework_process_metrics::RingInventory;
    let folder = copy_golden("listing");
    let coarse = folder.join("t2.ring");
    let hidden = folder.join("pending");
    fs::rename(&coarse, &hidden).unwrap();
    let listed = RingInventory::observe(&folder).unwrap();
    let ids = read_series(&folder, 0, u64::MAX / 2, None).unwrap().metrics.into_iter().map(|(name, _)| name).collect::<Vec<_>>();
    let before = read_available_series(&folder, 0, u64::MAX / 2, &ids).unwrap();
    fs::rename(hidden, coarse).unwrap();
    assert_eq!(listed.tiers(), &[0, 1]);
    assert_eq!(listed.read_available_series_until(0, u64::MAX / 2, &ids, &|| false).unwrap(), before);
    let next = RingInventory::observe(&folder).unwrap();
    let after = read_available_series(&folder, 0, u64::MAX / 2, &ids).unwrap();
    assert_eq!(next.tiers(), &[0, 1, 2]);
    assert_ne!(before, after);
    assert_eq!(next.read_available_series_until(0, u64::MAX / 2, &ids, &|| false).unwrap(), after);
    fs::remove_dir_all(folder).unwrap();
}

#[test]
fn a_sparse_ring_without_a_head_yields_the_committed_rows_across_read_blocks() {
    let fields = sparse_case("sparse-window.tsv");
    let [buckets, width, first, last, _] = fields[..] else { panic!("sparse window fixture") };
    let folder = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("metrics-sparse-{}", std::process::id()));
    write_sparse_ring(&folder, &["m".into()], width, buckets, 0, &[(first, 0, 1.0), (last, 0, 2.0)]);
    let series = read_series(&folder, 0, last + width, None).unwrap();
    assert_eq!(series.metrics[0].1.iter().map(|point| (point.start, point.sum)).collect::<Vec<_>>(), [(first, 1.0), (last, 2.0)]);
    fs::remove_dir_all(folder).unwrap();
}

#[test]
fn sparse_columns_keep_their_own_committed_rows_in_time_order() {
    let fields = sparse_case("sparse-columns.tsv");
    let [columns, rows, width, _] = fields[..] else { panic!("sparse columns fixture") };
    let folder = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("metrics-columns-{}", std::process::id()));
    let ids = (0..columns).map(|column| format!("m{column:02}")).collect::<Vec<_>>();
    let points = (1..=rows).map(|step| (step * width, (step % columns) as usize, step as f64)).collect::<Vec<_>>();
    write_sparse_ring(&folder, &ids, width, rows, rows * width, &points);
    let series = read_series(&folder, 0, (rows + 1) * width, None).unwrap();
    assert_eq!(series.metrics.len(), ids.len());
    for (column, (name, observed)) in series.metrics.iter().enumerate() {
        assert_eq!(name, &ids[column]);
        let expected = points.iter().filter(|point| point.1 == column).map(|point| (point.0, point.2)).collect::<Vec<_>>();
        assert_eq!(observed.iter().map(|point| (point.start, point.sum)).collect::<Vec<_>>(), expected);
    }
    fs::remove_dir_all(folder).unwrap();
}

#[test]
fn every_golden_query_equals_the_checked_in_series() {
    let expected = expected();
    let queries = queries();
    assert_eq!(expected.len(), queries.len());
    assert!(expected.iter().map(|(_, rows)| rows.len()).sum::<usize>() > 40);
    for ((name, from, to), (expected_name, rows)) in queries.iter().zip(&expected) {
        assert_eq!(name, expected_name);
        let series = read_series(&golden(), *from, *to, None).expect("series");
        assert_eq!(&flatten(&series), rows, "query {name}");
    }
}

#[test]
fn a_merged_series_is_ordered_never_overlaps_and_gets_finer_towards_now() {
    let series = read_series(&golden(), 0, u64::MAX / 2, None).expect("series");
    let mut tiers = std::collections::BTreeSet::new();
    for (id, points) in &series.metrics {
        for pair in points.windows(2) {
            assert!(pair[0].start + pair[0].width <= pair[1].start, "{id} overlaps");
            assert!(pair[0].tier >= pair[1].tier, "{id} is finer in the past");
        }
        tiers.extend(points.iter().map(|point| point.tier));
    }
    assert_eq!(tiers.len(), 3);
    assert!(series.metrics.iter().flat_map(|(_, points)| points).any(|point| point.partial));
}

#[test]
fn ids_narrow_the_metrics_and_unknown_ids_and_empty_ranges_are_refused_in_both_languages() {
    let ids = vec!["ready.stage".to_owned()];
    let all = read_series(&golden(), 0, u64::MAX / 2, None).expect("all");
    let narrow = read_series(&golden(), 0, u64::MAX / 2, Some(&ids)).expect("narrow");
    assert_eq!(narrow.metrics.len(), 1);
    assert_eq!(narrow.metrics[0], *all.metrics.iter().find(|(id, _)| id == "ready.stage").expect("stage"));
    let two = [all.metrics.last().unwrap().0.clone(), all.metrics[0].0.clone(), all.metrics.last().unwrap().0.clone()];
    let projected = read_series(&golden(), 0, u64::MAX / 2, Some(&two)).expect("reordered selection");
    assert_eq!(projected.metrics, two.iter().map(|name| all.metrics.iter().find(|(id, _)| id == name).unwrap().clone()).collect::<Vec<_>>());
    let unknown = read_series(&golden(), 0, 10, Some(&["x.y".to_owned()])).expect_err("unknown");
    assert!(matches!(unknown, MetricsError::Unknown(_)));
    assert!(unknown.to_string().contains(" / ") && unknown.to_string().contains("Kennungen"));
    let reversed = read_series(&golden(), 10, 10, None).expect_err("empty");
    assert!(reversed.to_string().contains("leer"));
    let absent = read_series(Path::new("/nonexistent-metrics-directory"), 0, 10, None).expect("absent");
    assert!(absent.metrics.is_empty());
}

#[test]
fn an_available_projection_preserves_the_order_and_values_of_every_published_id() {
    let path = golden();
    let (_, from, to) = queries().remove(0);
    let selections = fs::read_to_string(path.join("selection.tsv")).unwrap();
    let ids = |cell: &str| cell.split(',').filter(|id| !id.is_empty()).map(str::to_owned).collect::<Vec<_>>();
    for row in selections.lines() {
        let (requested, published) = row.split_once('\t').unwrap();
        let expected = read_series(&path, from, to, Some(&ids(published))).unwrap();
        assert_eq!(read_available_series(&path, from, to, &ids(requested)).unwrap(), expected);
    }
}

#[test]
fn a_torn_row_reads_as_absent() {
    let directory = copy_golden("torn");
    let whole = read_series(&directory, 0, u64::MAX / 2, None).expect("whole");
    let newest = whole.metrics.iter().flat_map(|(_, points)| points).filter(|point| point.tier == 0).map(|point| point.start).max().expect("newest");
    let bytes = fs::read(directory.join("t0.ring")).expect("t0");
    let data_offset = u32::from_le_bytes(bytes[28..32].try_into().expect("offset")) as u64;
    let buckets = u32::from_le_bytes(bytes[12..16].try_into().expect("buckets")) as u64;
    let row_bytes = u32::from_le_bytes(bytes[24..28].try_into().expect("row")) as u64;
    let slot = data_offset + (newest / 1000 % buckets) * row_bytes;
    let mut file = OpenOptions::new().write(true).open(directory.join("t0.ring")).expect("open");
    file.seek(SeekFrom::Start(slot + row_bytes - 8)).expect("seek");
    file.write_all(&[0xab; 8]).expect("tear");
    let torn = read_series(&directory, 0, u64::MAX / 2, None).expect("torn");
    assert!(!flatten(&torn).iter().any(|(_, point)| point.tier == 0 && point.start == newest));
    assert!(flatten(&torn).iter().any(|(_, point)| point.tier == 0));
    file.seek(SeekFrom::Start(40)).expect("seek head");
    file.write_all(&[0; 8]).expect("clear head");
    assert_eq!(flatten(&read_series(&directory, 0, u64::MAX / 2, None).expect("scan")), flatten(&torn));
    let _ = fs::remove_dir_all(&directory);
}

#[test]
fn the_latest_committed_row_survives_a_lagging_head_at_wrap() {
    let directory = copy_golden("lagging-head");
    let full = read_series(&directory, 0, u64::MAX / 2, None).expect("series");
    let path = directory.join("t0.ring");
    let bytes = fs::read(&path).expect("ring");
    let head = u64::from_le_bytes(bytes[40..48].try_into().unwrap());
    let width = u32::from_le_bytes(bytes[8..12].try_into().unwrap()) as u64;
    let buckets = u32::from_le_bytes(bytes[12..16].try_into().unwrap()) as u64;
    assert_eq!(head / width % buckets, buckets - 1, "the current head ends at the physical wrap");
    let mut file = OpenOptions::new().write(true).open(path).expect("open");
    file.seek(SeekFrom::Start(40)).unwrap();
    file.write_all(&(head - 2 * width).to_le_bytes()).unwrap();
    assert_eq!(read_series(&directory, 0, u64::MAX / 2, None).unwrap(), full);
    let _ = fs::remove_dir_all(&directory);
}

#[test]
fn clutter_and_noncanonical_names_do_not_change_the_tier_series() {
    let directory = copy_golden("clutter");
    let expected = flatten(&read_series(&directory, 0, u64::MAX / 2, None).expect("series"));
    fs::copy(directory.join("t0.ring"), directory.join("t00.ring")).expect("alias");
    for index in 0..65 {
        fs::write(directory.join(format!("unrelated-{index}")), []).expect("clutter");
    }
    assert_eq!(flatten(&read_series(&directory, 0, u64::MAX / 2, None).expect("series")), expected);
    let _ = fs::remove_dir_all(&directory);
}

#[test]
fn a_window_opens_only_the_tiers_that_can_contribute() {
    use semio_framework_process_metrics::metric_window_totals_with;
    let mut opened = Vec::new();
    let totals = metric_window_totals_with(&golden(), &["host.cpu.busy".to_owned()], 1_800_000_120_000, &[1], |path, tier| {
        opened.push(tier);
        fs::File::open(path).map(Into::into)
    }).expect("window");
    assert_eq!(opened, [0]);
    assert_eq!(totals["host.cpu.busy"], [80]);
}
