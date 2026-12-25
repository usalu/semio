//! 🔮️ Reads the interchange goldens with third-party libraries (`dxf`, `csv`, `roxmltree`, `kurbo`, `serde_json`)
//! and checks them against the figures of the golden report.

#[cfg(test)]
mod tests {
    use dxf::entities::EntityType;
    use kurbo::{BezPath, PathSeg, Point, Shape};
    use std::collections::BTreeMap;

    fn fixture(name: &str) -> std::path::PathBuf {
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../🧫️fixtures").join(name)
    }

    fn text(name: &str) -> String {
        std::fs::read_to_string(fixture(name)).expect(name)
    }

    fn report() -> serde_json::Value {
        serde_json::from_str(&text("🏆️report.en.json")).expect("report json")
    }

    fn close(a: f64, b: f64, tolerance: f64) {
        assert!((a - b).abs() <= tolerance, "{a} != {b}");
    }

    fn path(d: &str) -> BezPath {
        BezPath::from_svg(d).expect(d)
    }

    fn subpaths(path: &BezPath) -> Vec<BezPath> {
        let mut out: Vec<BezPath> = Vec::new();
        for element in path.elements() {
            if matches!(element, kurbo::PathEl::MoveTo(_)) {
                out.push(BezPath::new());
            }
            out.last_mut().unwrap().push(*element);
        }
        out
    }

    fn net_area(path: &BezPath) -> f64 {
        let loops = subpaths(path);
        loops[0].area().abs() - loops[1..].iter().map(|l| l.area().abs()).sum::<f64>()
    }

    fn length(path: &BezPath) -> f64 {
        path.segments().map(|s: PathSeg| kurbo::ParamCurveArclen::arclen(&s, 1e-6)).sum()
    }

    fn part_paths() -> BTreeMap<String, (u64, BezPath)> {
        let mut reader = csv::Reader::from_path(fixture("🏆️parts.csv")).expect("csv");
        let header = reader.headers().unwrap().clone();
        let at = |name: &str| header.iter().position(|h| h == name).expect(name);
        reader
            .records()
            .map(|record| {
                let record = record.expect("record");
                let mut shape = path(&record[at("outline")]);
                if !record[at("holes")].is_empty() {
                    shape.extend(path(&record[at("holes")]).elements().iter().copied());
                }
                (record[at("id")].to_string(), (record[at("quantity")].parse().unwrap(), shape))
            })
            .collect()
    }

    #[test]
    fn csv_and_path_geometry_agree_with_the_report() {
        let parts = part_paths();
        let report = report();
        let mut cut = 0.0;
        for row in report["parts"].as_array().unwrap() {
            let (quantity, shape) = &parts[row["partId"].as_str().unwrap()];
            assert_eq!(row["quantity"].as_u64().unwrap(), *quantity);
            close(net_area(shape), row["areaMm2"].as_f64().unwrap(), 0.05);
            cut += row["placed"].as_f64().unwrap() * length(shape);
        }
        close(cut, report["metrics"]["cutLength"].as_f64().unwrap(), 0.05);
    }

    #[test]
    fn german_part_list_reads_alike() {
        let mut reader = csv::ReaderBuilder::new().delimiter(b';').from_path(fixture("📊️parts.csv")).unwrap();
        let rows: Vec<csv::StringRecord> = reader.records().map(Result::unwrap).collect();
        assert_eq!(rows.len(), 2);
        assert_eq!((&rows[0][0], &rows[0][1], &rows[0][3]), ("Side, left", "2", "300,5"));
    }

    #[test]
    fn svg_page_is_well_formed_and_placed_where_the_report_says() {
        let source = text("🏆️page.svg");
        let document = roxmltree::Document::parse(&source).expect("svg");
        assert_eq!(document.root_element().attribute("width"), Some("400mm"));
        let definitions: Vec<_> = document.descendants().filter(|n| n.has_attribute("data-nest-part")).collect();
        assert_eq!(definitions.len(), 4);
        let report = report();
        let areas: BTreeMap<&str, f64> = report["parts"].as_array().unwrap().iter().map(|p| (p["partId"].as_str().unwrap(), p["areaMm2"].as_f64().unwrap())).collect();
        let (mut width, mut height): (f64, f64) = (0.0, 0.0);
        for node in document.descendants().filter(|n| n.has_tag_name(("http://www.w3.org/2000/svg", "path"))) {
            let Some(instance) = node.attribute("data-nest-instance") else { continue };
            let shape = path(node.attribute("d").unwrap());
            close(net_area(&shape), areas[instance.split('#').next().unwrap()], 0.05);
            if node.attribute("stroke-dasharray").is_none() {
                let b = shape.bounding_box();
                width = width.max(b.x1);
                height = height.max(200.0 - b.y0);
            }
        }
        close(width, report["sheets"][0]["usedWidthMm"].as_f64().unwrap(), 0.01);
        close(height, report["sheets"][0]["usedHeightMm"].as_f64().unwrap(), 0.01);
    }

    fn polyline(polyline: &dxf::entities::Polyline) -> BezPath {
        let vertices: Vec<_> = polyline.vertices().map(|v| (Point::new(v.location.x, v.location.y), v.bulge)).collect();
        let mut out = BezPath::new();
        out.move_to(vertices[0].0);
        for (index, &(from, bulge)) in vertices.iter().enumerate() {
            let to = vertices[(index + 1) % vertices.len()].0;
            if bulge == 0.0 {
                out.line_to(to);
            } else {
                let sweep = 4.0 * bulge.atan();
                let radius = from.distance(to) / (2.0 * (sweep / 2.0).sin().abs());
                let arc = kurbo::SvgArc { from, to, radii: kurbo::Vec2::new(radius, radius), x_rotation: 0.0, large_arc: sweep.abs() > std::f64::consts::PI, sweep: sweep > 0.0 };
                kurbo::Arc::from_svg_arc(&arc).expect("arc").to_cubic_beziers(1e-7, |a, b, c| out.curve_to(a, b, c));
            }
        }
        out.close_path();
        out
    }

    #[test]
    fn dxf_page_loads_with_blocks_and_inserts_matching_the_svg() {
        let drawing = dxf::Drawing::load_file(fixture("🏆️page.dxf")).expect("dxf");
        assert_eq!(drawing.header.default_drawing_units, dxf::enums::Units::Millimeters);
        let blocks: BTreeMap<String, BezPath> = drawing
            .blocks()
            .map(|block| {
                let mut shape = BezPath::new();
                for entity in &block.entities {
                    let EntityType::Polyline(line) = &entity.specific else { panic!("unexpected block entity") };
                    shape.extend(polyline(line).elements().iter().copied());
                }
                (block.name.clone(), shape)
            })
            .collect();
        let report = report();
        let mut inserts: BTreeMap<String, u64> = BTreeMap::new();
        for entity in drawing.entities() {
            let EntityType::Insert(insert) = &entity.specific else { continue };
            *inserts.entry(insert.name.clone()).or_default() += 1;
            if entity.common.layer == "PARTS" {
                let map = kurbo::Affine::translate((insert.location.x, insert.location.y)) * kurbo::Affine::rotate(insert.rotation.to_radians()) * kurbo::Affine::scale_non_uniform(insert.x_scale_factor, insert.y_scale_factor);
                let b = (map * blocks[&insert.name].clone()).bounding_box();
                assert!(b.x0 >= -0.02 && b.y0 >= -0.02 && b.x1 <= 400.02 && b.y1 <= 200.02, "{} {b:?}", insert.name);
            }
        }
        for row in report["parts"].as_array().unwrap() {
            let id = row["partId"].as_str().unwrap();
            assert_eq!(inserts[id], row["quantity"].as_u64().unwrap());
            close(net_area(&blocks[id]), row["areaMm2"].as_f64().unwrap(), 0.5);
        }
    }

    #[test]
    fn drawn_inputs_read_alike() {
        let drawing = dxf::Drawing::load_file(fixture("📐️drawn.dxf")).expect("dxf");
        assert_eq!(drawing.header.default_drawing_units, dxf::enums::Units::Inches);
        assert_eq!(drawing.entities().filter(|e| matches!(e.specific, EntityType::Insert(_))).count(), 2);
        let source = text("🎨️drawn.svg");
        let document = roxmltree::Document::parse_with_options(&source, roxmltree::ParsingOptions { allow_dtd: true, ..Default::default() }).expect("svg");
        let washer = document.descendants().find(|n| n.attribute("id") == Some("washer")).unwrap();
        close(net_area(&path(washer.attribute("d").unwrap())), std::f64::consts::PI * 375.0, 0.05);
    }

    #[test]
    fn german_report_has_the_same_figures() {
        let german: serde_json::Value = serde_json::from_str(&text("🏆️report.de.json")).unwrap();
        assert_eq!(german["metrics"], report()["metrics"]);
        assert_eq!(german["language"], "de");
    }
}
