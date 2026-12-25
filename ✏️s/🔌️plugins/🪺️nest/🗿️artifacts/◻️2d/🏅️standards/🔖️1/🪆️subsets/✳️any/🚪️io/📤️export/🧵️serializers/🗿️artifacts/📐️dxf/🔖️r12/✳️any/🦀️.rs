//! 📤️ `s.nest.nest2d` → ASCII DXF R12 in millimetres: one block per part, one insert per copy at its pose, sheets,
//! holes and zones as closed polylines. Arcs stay bulges; cubics become polylines within the flattening tolerance.
//! 📎 https://help.autodesk.com/view/OARX/2023/ENU/?guid=GUID-235B22E0-A567-4CF6-92D3-38A2306D73F3

use super::geometry::{flatten_segment, number, Affine, FLATTEN_TOLERANCE};
use super::layout::{page, stock_contour};
use crate::schema::snapshot::{Nest2dContour, Nest2dSegment, Nest2dSnapshot, Nest2dZoneKind};
use std::collections::BTreeSet;

fn pair(out: &mut String, code: i32, value: impl AsRef<str>) {
    out.push_str(&format!("{code}\n{}\n", value.as_ref()));
}

fn polyline(out: &mut String, contour: &Nest2dContour, layer: &str, map: &Affine) {
    let mirrored = map.similarity() == Some(true);
    let mut vertices: Vec<([f64; 2], f64)> = Vec::new();
    let mut from = contour.start;
    for segment in &contour.segments {
        match segment {
            Nest2dSegment::Line(_) => vertices.push((from, 0.0)),
            Nest2dSegment::Arc(s) => vertices.push((from, s.bulge)),
            Nest2dSegment::Cubic(_) => {
                let mut points = vec![from];
                flatten_segment(from, segment, FLATTEN_TOLERANCE, &mut points);
                points.pop();
                vertices.extend(points.into_iter().map(|p| (p, 0.0)));
            }
        }
        from = segment.to();
    }
    if super::geometry::distance(from, contour.start) > 1e-9 {
        vertices.push((from, 0.0));
    }
    pair(out, 0, "POLYLINE");
    pair(out, 8, layer);
    pair(out, 66, "1");
    pair(out, 70, "1");
    for (p, bulge) in vertices {
        let p = map.apply(p);
        pair(out, 0, "VERTEX");
        pair(out, 8, layer);
        pair(out, 10, number(p[0]));
        pair(out, 20, number(p[1]));
        if bulge != 0.0 {
            pair(out, 42, number(if mirrored { -bulge } else { bulge }));
        }
    }
    pair(out, 0, "SEQEND");
    pair(out, 8, layer);
}

/// 🔤️ Block names that are valid DXF symbols and unique, in part order.
pub fn block_names(snapshot: &Nest2dSnapshot) -> Vec<String> {
    let mut taken = BTreeSet::new();
    snapshot
        .parts
        .iter()
        .map(|part| {
            let clean: String = part.id.chars().map(|c| if c.is_alphanumeric() || matches!(c, '-' | '_' | '$') { c } else { '_' }).collect();
            let mut name = clean.clone();
            let mut index = 1;
            while !taken.insert(name.to_uppercase()) {
                index += 1;
                name = format!("{clean}_{index}");
            }
            name
        })
        .collect()
}

/// 🛫️ The whole document as DXF text.
pub fn serialize(snapshot: &Nest2dSnapshot) -> String {
    let drawn = page(snapshot, true);
    let names = block_names(snapshot);
    let mut out = String::new();
    let mut layers: BTreeSet<String> = ["PARTS", "STOCK", "UNPLACED"].map(str::to_string).into();
    let zone_layer = |kind: &Nest2dZoneKind| match kind {
        Nest2dZoneKind::Defect => "DEFECT".to_string(),
        Nest2dZoneKind::Quality(q) => format!("QUALITY_{}", q.grade),
    };
    layers.extend(snapshot.stock.iter().flat_map(|s| s.zones.iter().map(|z| zone_layer(&z.kind))));
    pair(&mut out, 0, "SECTION");
    pair(&mut out, 2, "HEADER");
    pair(&mut out, 9, "$ACADVER");
    pair(&mut out, 1, "AC1009");
    pair(&mut out, 9, "$INSUNITS");
    pair(&mut out, 70, "4");
    pair(&mut out, 0, "ENDSEC");
    pair(&mut out, 0, "SECTION");
    pair(&mut out, 2, "TABLES");
    pair(&mut out, 0, "TABLE");
    pair(&mut out, 2, "LAYER");
    pair(&mut out, 70, layers.len().to_string());
    for layer in &layers {
        pair(&mut out, 0, "LAYER");
        pair(&mut out, 2, layer);
        pair(&mut out, 70, "0");
        pair(&mut out, 62, "7");
        pair(&mut out, 6, "CONTINUOUS");
    }
    pair(&mut out, 0, "ENDTAB");
    pair(&mut out, 0, "ENDSEC");
    pair(&mut out, 0, "SECTION");
    pair(&mut out, 2, "BLOCKS");
    for (part, name) in snapshot.parts.iter().zip(&names) {
        pair(&mut out, 0, "BLOCK");
        pair(&mut out, 8, "0");
        pair(&mut out, 2, name);
        pair(&mut out, 70, "0");
        pair(&mut out, 10, "0");
        pair(&mut out, 20, "0");
        pair(&mut out, 3, name);
        for contour in std::iter::once(&part.outline).chain(&part.holes) {
            polyline(&mut out, contour, "PARTS", &Affine::IDENTITY);
        }
        pair(&mut out, 0, "ENDBLK");
        pair(&mut out, 8, "0");
    }
    pair(&mut out, 0, "ENDSEC");
    pair(&mut out, 0, "SECTION");
    pair(&mut out, 2, "ENTITIES");
    for sheet in &drawn.sheets {
        let map = Affine::translate(sheet.origin[0], sheet.origin[1]);
        polyline(&mut out, &stock_contour(sheet.stock), "STOCK", &map);
        for hole in &sheet.stock.holes {
            polyline(&mut out, hole, "STOCK", &map);
        }
        for zone in &sheet.stock.zones {
            polyline(&mut out, &zone.outline, &zone_layer(&zone.kind), &map);
        }
    }
    for instance in &drawn.instances {
        let index = snapshot.parts.iter().position(|p| p.id == instance.part.id).unwrap_or_default();
        pair(&mut out, 0, "INSERT");
        pair(&mut out, 8, if instance.sheet.is_some() { "PARTS" } else { "UNPLACED" });
        pair(&mut out, 2, &names[index]);
        pair(&mut out, 10, number(instance.pose.x));
        pair(&mut out, 20, number(instance.pose.y));
        pair(&mut out, 41, if instance.pose.mirrored { "-1" } else { "1" });
        pair(&mut out, 42, "1");
        pair(&mut out, 50, number(instance.pose.angle));
    }
    pair(&mut out, 0, "ENDSEC");
    pair(&mut out, 0, "EOF");
    out
}

/// 🛫️ The DXF bytes.
pub fn serialize_bytes(snapshot: &Nest2dSnapshot) -> Vec<u8> {
    serialize(snapshot).into_bytes()
}
