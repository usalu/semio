//! 🧪️ Interchange laws over the language-agnostic fixtures in `🧫️fixtures`.

use semio_s_artifact_nest_2d_v1 as artifact;

use artifact::io::interchange::assembly::{Imported, ImportOptions};
use artifact::io::interchange::error::{InterchangeError, Language};
use artifact::io::interchange::geometry::{bounds, flatten, perimeter};
use artifact::io::interchange::report::{report, ReportViolation};
use artifact::io::interchange::{csv_export, csv_import, dxf_export, dxf_import, report_json, report_text, svg_export, svg_import};
use artifact::schema::snapshot::{contour_area, validate_snapshot, Nest2dContour, Nest2dInstanceKey, Nest2dPlacement, Nest2dPose, Nest2dSnapshot};

const DRAWN_SVG: &str = include_str!("🧫️fixtures/🎨️drawn.svg");
const DRAWN_DXF: &str = include_str!("🧫️fixtures/📐️drawn.dxf");
const PARTS_CSV: &str = include_str!("🧫️fixtures/📊️parts.csv");
const PLACEMENTS: &str = include_str!("🧫️fixtures/📌️placements.tsv");
const REFUSALS: &str = include_str!("🧫️fixtures/🚫️refusals.json");

fn options() -> ImportOptions {
    ImportOptions::default()
}

fn watch() -> impl FnMut(usize, usize) -> bool {
    |_, _| true
}

fn svg(text: &str) -> Result<Imported, InterchangeError> {
    svg_import::deserialize(text, &options(), &mut watch())
}

fn dxf(text: &str) -> Result<Imported, InterchangeError> {
    dxf_import::deserialize(text, &options(), &mut watch())
}

fn csv(text: &str) -> Result<Imported, InterchangeError> {
    csv_import::deserialize(text, &options(), &mut watch())
}

fn document() -> Nest2dSnapshot {
    let mut snapshot = svg(DRAWN_SVG).expect("drawn svg").into_snapshot();
    snapshot.placements = PLACEMENTS
        .lines()
        .map(|line| {
            let f: Vec<&str> = line.split('\t').collect();
            Nest2dPlacement { part_id: f[0].into(), copy: f[1].parse().unwrap(), stock_id: f[2].into(), stock_copy: f[3].parse().unwrap(), pose: Nest2dPose { x: f[4].parse().unwrap(), y: f[5].parse().unwrap(), angle: f[6].parse().unwrap(), mirrored: f[7] == "true" }, pinned: false }
        })
        .collect();
    validate_snapshot(&snapshot).expect("valid document");
    snapshot
}

fn close(a: f64, b: f64, tolerance: f64) {
    assert!((a - b).abs() <= tolerance, "{a} != {b}");
}

fn same_shape(a: &Nest2dContour, b: &Nest2dContour, tolerance: f64) {
    close(contour_area(a).abs(), contour_area(b).abs(), tolerance * perimeter(a).max(1.0));
    let (x, y) = (bounds(flatten(a, 1e-4)), bounds(flatten(b, 1e-4)));
    for i in 0..4 {
        close(x[i], y[i], tolerance);
    }
}

fn find<'a>(imported: &'a Imported, id: &str) -> &'a artifact::schema::snapshot::Nest2dPart {
    imported.parts.iter().find(|p| p.id == id).unwrap_or_else(|| panic!("part {id} in {:?}", imported.parts.iter().map(|p| &p.id).collect::<Vec<_>>()))
}

#[test]
fn svg_drawing_yields_parts_holes_stock_and_zones() {
    let imported = svg(DRAWN_SVG).unwrap();
    assert_eq!(imported.parts.len(), 4);
    let washer = find(&imported, "washer");
    assert_eq!(washer.holes.len(), 1);
    close(contour_area(&washer.outline).abs(), std::f64::consts::PI * 400.0, 1e-6);
    close(contour_area(&washer.holes[0]).abs(), std::f64::consts::PI * 25.0, 1e-6);
    close(contour_area(&find(&imported, "plate").outline).abs(), 1800.0, 1e-9);
    let leaf = bounds(flatten(&find(&imported, "leaf").outline, 1e-4));
    close(leaf[2], 40.0, 1e-3);
    close(contour_area(&find(&imported, "part-001").outline).abs(), 1200.0, 1e-9);
    let board = &imported.stock[0];
    assert_eq!(board.id, "board");
    assert_eq!(board.zones.len(), 2);
    assert!(matches!(board.outline, artifact::schema::snapshot::Nest2dStockOutline::Rectangle(r) if r.width == 400.0 && r.height == 200.0));
    close(bounds(flatten(&board.zones[0].outline, 1e-4))[1], 140.0, 1e-9);
    assert_eq!(imported.warnings.iter().map(|w| w.localized(Language::En)).collect::<Vec<_>>(), ["ignored: text"]);
}

#[test]
fn dxf_drawing_counts_inserts_joins_arcs_and_converts_inches() {
    let imported = dxf(DRAWN_DXF).unwrap();
    assert_eq!(imported.parts.len(), 3);
    let disc = find(&imported, "disc");
    assert_eq!((disc.quantity, disc.holes.len()), (2, 1));
    close(contour_area(&disc.outline).abs(), std::f64::consts::PI * (2.0 * 25.4_f64).powi(2), 1e-6);
    let slot = find(&imported, "part-001");
    close(contour_area(&slot.outline).abs(), (8.0 + std::f64::consts::PI) * 25.4 * 25.4, 1e-6);
    assert!(imported.parts.iter().any(|p| p.outline.segments.iter().any(|s| s.kind() == "Cubic")));
    assert_eq!(imported.stock.len(), 1);
    assert!(imported.warnings.iter().any(|w| w.localized(Language::De) == "ignoriert: TEXT"));
}

#[test]
fn csv_part_list_reads_german_headers_and_decimal_commas() {
    let imported = csv(PARTS_CSV).unwrap();
    assert_eq!(imported.parts.len(), 2);
    let side = imported.parts.iter().find(|p| p.label.as_deref() == Some("Side, left")).unwrap();
    assert_eq!((side.quantity, side.minimum_grade, side.allowed_stock_ids.len()), (2, Some(2), 2));
    close(contour_area(&side.outline), 600.0 * 300.5, 1e-9);
    assert_eq!(imported.warnings.len(), 1);
    let again = csv(&csv_export::serialize(&imported.clone().into_snapshot())).unwrap();
    assert_eq!(again.parts, imported.parts);
}

#[test]
fn exports_round_trip_through_their_importers() {
    let snapshot = document();
    let from_svg = svg(&svg_export::serialize(&snapshot)).unwrap();
    let from_csv = csv(&csv_export::serialize(&snapshot)).unwrap();
    let from_dxf = dxf(&dxf_export::serialize(&snapshot)).unwrap();
    for (name, imported) in [("svg", &from_svg), ("csv", &from_csv), ("dxf", &from_dxf)] {
        assert_eq!(imported.parts.len(), snapshot.parts.len(), "{name}");
        for part in &snapshot.parts {
            let other = find(imported, &part.id);
            assert_eq!(other.quantity, part.quantity, "{name} {}", part.id);
            assert_eq!(other.holes.len(), part.holes.len(), "{name} {}", part.id);
            same_shape(&other.outline, &part.outline, 0.02);
        }
    }
    assert_eq!(from_svg.stock.len(), snapshot.stock.len());
    for (a, b) in from_svg.stock.iter().zip(&snapshot.stock) {
        assert_eq!((&a.id, a.quantity, a.zones.len(), &a.margin), (&b.id, b.quantity, b.zones.len(), &b.margin));
        for (x, y) in a.zones.iter().zip(&b.zones) {
            assert_eq!(x.kind, y.kind);
            same_shape(&x.outline, &y.outline, 1e-6);
        }
    }
    assert_eq!(from_dxf.stock.len(), snapshot.stock.len());
    assert_eq!(from_dxf.stock[0].zones.len(), 2);
}

#[test]
fn every_attribute_survives_svg_and_csv() {
    let mut snapshot = csv(PARTS_CSV).unwrap().into_snapshot();
    let part = &mut snapshot.parts[0];
    part.priority = -3;
    part.value = 2.5;
    part.mirrorable = true;
    part.grain_degrees = Some(90.0);
    part.material = Some("Birke <&> \"A\"".into());
    part.spacing = Some(1.5);
    part.group = Some("g;1".into());
    assert_eq!(svg(&svg_export::serialize(&snapshot)).unwrap().parts, snapshot.parts);
    assert_eq!(csv(&csv_export::serialize(&snapshot)).unwrap().parts, snapshot.parts);
}

#[test]
fn refusals_are_named() {
    let cases: Vec<[String; 3]> = REFUSALS.lines().filter(|l| l.trim_start().starts_with('[') && l.len() > 2).map(|l| strings(l)).collect();
    assert!(cases.len() >= 20);
    for [format, input, code] in cases {
        let result = match format.as_str() {
            "svg" => svg(&input),
            "dxf" => dxf(&input),
            _ => csv(&input),
        };
        let error = result.expect_err(&input);
        assert_eq!(error.refusal.code(), code, "{input} -> {error}");
        assert_ne!(error.localized(Language::En), error.localized(Language::De));
    }
}

fn strings(line: &str) -> [String; 3] {
    let mut out = Vec::new();
    let mut chars = line.chars();
    while let Some(c) = chars.next() {
        if c != '"' {
            continue;
        }
        let mut text = String::new();
        while let Some(c) = chars.next() {
            match c {
                '"' => break,
                '\\' => text.push(match chars.next().unwrap() {
                    'n' => '\n',
                    'r' => '\r',
                    other => other,
                }),
                other => text.push(other),
            }
        }
        out.push(text);
    }
    out.try_into().unwrap()
}

#[test]
fn imports_report_progress_and_cancel() {
    let mut calls = 0;
    let error = svg_import::deserialize(DRAWN_SVG, &options(), &mut |_, _| {
        calls += 1;
        calls < 3
    })
    .unwrap_err();
    assert_eq!(error.refusal.code(), "interchange.cancelled");
    for text in [DRAWN_DXF] {
        assert_eq!(dxf_import::deserialize(text, &options(), &mut |_, _| false).unwrap_err().refusal.code(), "interchange.cancelled");
    }
    assert_eq!(csv_import::deserialize(PARTS_CSV, &options(), &mut |_, _| false).unwrap_err().refusal.code(), "interchange.cancelled");
}

fn golden(name: &str, actual: &str) {
    let directory = option_env!("NEST2D_INTERCHANGE_FIXTURES").map(std::path::PathBuf::from).unwrap_or_else(|| std::path::Path::new(option_env!("CARGO_MANIFEST_DIR").expect("fixture directory")).join("../../🪆️subsets/✳️any/🚪️io/🔁️interchange/🧪️tests/🧫️fixtures"));
    let path = directory.join(name);
    if std::env::var_os("NEST2D_WRITE_GOLDEN").is_some() {
        std::fs::write(&path, actual).unwrap();
    }
    assert_eq!(std::fs::read_to_string(&path).unwrap_or_default(), actual, "{name}");
}

#[test]
fn exports_and_reports_match_the_goldens() {
    let snapshot = document();
    let violations = [ReportViolation { kind: "Overlap".into(), instances: vec![Nest2dInstanceKey { part_id: "leaf".into(), copy: 0 }] }];
    let figures = report(&snapshot, &violations);
    assert_eq!((figures.placed_count, figures.unplaced.len(), figures.pierce_count), (3, 1, 4));
    golden("🏆️page.svg", &svg_export::serialize(&snapshot));
    golden("🏆️page.dxf", &dxf_export::serialize(&snapshot));
    golden("🏆️parts.csv", &csv_export::serialize(&snapshot));
    golden("🏆️report.en.json", &report_json::serialize(&figures, Language::En));
    golden("🏆️report.de.json", &report_json::serialize(&figures, Language::De));
    golden("🏆️report.en.txt", &report_text::serialize(&figures, Language::En));
    golden("🏆️report.de.txt", &report_text::serialize(&figures, Language::De));
}

#[test]
fn ellipses_rounded_corners_and_elliptical_arcs_keep_their_area() {
    let drawn = svg("<svg width=\"200mm\" viewBox=\"0 0 200 200\"><ellipse id=\"e\" cx=\"40\" cy=\"20\" rx=\"40\" ry=\"20\"/><rect id=\"r\" x=\"100\" y=\"0\" width=\"40\" height=\"20\" rx=\"5\"/><path id=\"h\" d=\"M0 100A30 10 0 0 1 60 100Z\"/><circle id=\"c\" cx=\"150\" cy=\"150\" r=\"10\" transform=\"matrix(2 0 0 1 -150 0)\"/></svg>").unwrap();
    let area = |id: &str| contour_area(&find(&drawn, id).outline).abs();
    let pi = std::f64::consts::PI;
    close(area("e"), pi * 800.0, 0.02);
    close(area("r"), 800.0 - (4.0 - pi) * 25.0, 1e-6);
    close(area("h"), pi * 150.0, 0.02);
    close(area("c"), pi * 200.0, 0.02);
    let ellipse = dxf("0\nSECTION\n2\nENTITIES\n0\nELLIPSE\n8\nPARTS\n10\n0\n20\n0\n11\n30\n21\n0\n40\n0.5\n0\nENDSEC\n0\nEOF\n").unwrap();
    close(contour_area(&ellipse.parts[0].outline).abs(), pi * 450.0, 0.02);
}
