//! 📤️ `s.nest.nest2d` → SVG 1.1 in millimetres: definitions that round-trip the parts and stock in `<defs>`, and the
//! drawn page (sheets, placed copies, unplaced copies) on named layers.
//! 📎 https://www.w3.org/TR/SVG11/

use super::fields::{path_data, path_data_all, part_field, stock_fields, PART_FIELDS};
use super::geometry::{map_contour, number, Affine};
use super::layout::{page, pose_map, stock_contour};
use super::xml::escape;
use crate::schema::snapshot::{Nest2dContour, Nest2dSnapshot, Nest2dStockOutline, Nest2dZoneKind};

fn data(name: &str, value: &str) -> String {
    format!(" data-{}=\"{}\"", name.replace('_', "-"), escape(value))
}

fn path(d: &str, extra: &str) -> String {
    format!("<path d=\"{d}\"{extra}/>")
}

/// 🛫️ The whole document as SVG text.
pub fn serialize(snapshot: &Nest2dSnapshot) -> String {
    let drawn = page(snapshot, false);
    let [x0, y0, x1, y1] = drawn.bounds;
    let (width, height) = ((x1 - x0).max(1.0), (y1 - y0).max(1.0));
    let view = Affine([1.0, 0.0, 0.0, -1.0, -x0, y1]);
    let world = |contour: &Nest2dContour, map: &Affine| path_data(&map_contour(&view.after(map), contour));
    let mut out = format!("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<svg xmlns=\"http://www.w3.org/2000/svg\" xmlns:inkscape=\"http://www.inkscape.org/namespaces/inkscape\" version=\"1.1\" width=\"{w}mm\" height=\"{h}mm\" viewBox=\"0 0 {w} {h}\">\n<defs>\n", w = number(width), h = number(height));
    for part in &snapshot.parts {
        let attributes: String = PART_FIELDS.iter().skip(1).map(|f| (f, part_field(part, f))).filter(|(_, v)| !v.is_empty()).map(|(f, v)| data(f, &v)).collect();
        let d = path_data_all(std::iter::once(&part.outline).chain(&part.holes));
        out.push_str(&path(&d, &format!(" data-nest-part=\"{}\"{attributes} fill-rule=\"evenodd\"", escape(&part.id))));
        out.push('\n');
    }
    for stock in &snapshot.stock {
        let attributes: String = stock_fields(stock).iter().skip(1).map(|(f, v)| data(f, v)).collect();
        let (kind, size) = match &stock.outline {
            Nest2dStockOutline::Rectangle(r) => ("rectangle", format!(" data-width=\"{}\" data-height=\"{}\"", number(r.width), number(r.height))),
            Nest2dStockOutline::Contour(_) => ("contour", String::new()),
        };
        out.push_str(&format!("<g data-nest-stock=\"{}\" data-outline=\"{kind}\"{attributes}>", escape(&stock.id)));
        out.push_str(&path(&path_data(&stock_contour(stock)), &format!(" data-nest-role=\"outline\"{size}")));
        for hole in &stock.holes {
            out.push_str(&path(&path_data(hole), " data-nest-role=\"hole\""));
        }
        for zone in &stock.zones {
            let kind = match zone.kind {
                Nest2dZoneKind::Defect => "defect".to_string(),
                Nest2dZoneKind::Quality(q) => format!("quality:{}", q.grade),
            };
            out.push_str(&path(&path_data(&zone.outline), &format!(" data-nest-zone=\"{}\" data-zone-kind=\"{kind}\"", escape(&zone.id))));
        }
        out.push_str("</g>\n");
    }
    out.push_str("</defs>\n<g id=\"stock\" inkscape:groupmode=\"layer\" inkscape:label=\"stock\" fill=\"none\" stroke=\"#000000\" stroke-width=\"0.5\">\n");
    for sheet in &drawn.sheets {
        let map = Affine::translate(sheet.origin[0], sheet.origin[1]);
        let name = format!("{}#{}", sheet.stock.id, sheet.copy);
        out.push_str(&format!("<g data-nest-instance=\"{n}\"><title>{n}</title>", n = escape(&name)));
        out.push_str(&path(&world(&stock_contour(sheet.stock), &map), ""));
        for hole in &sheet.stock.holes {
            out.push_str(&path(&world(hole, &map), ""));
        }
        for zone in &sheet.stock.zones {
            out.push_str(&path(&world(&zone.outline, &map), " stroke=\"#c00000\" stroke-dasharray=\"4 2\""));
        }
        out.push_str("</g>\n");
    }
    out.push_str("</g>\n<g id=\"parts\" inkscape:groupmode=\"layer\" inkscape:label=\"parts\" fill=\"none\" stroke=\"#0000ff\" stroke-width=\"0.25\">\n");
    for instance in &drawn.instances {
        let map = view.after(&pose_map(&instance.pose));
        let contours: Vec<_> = std::iter::once(&instance.part.outline).chain(&instance.part.holes).map(|c| map_contour(&map, c)).collect();
        let name = format!("{}#{}", instance.part.id, instance.copy);
        let dashed = if instance.sheet.is_none() { " stroke-dasharray=\"2 2\"" } else { "" };
        out.push_str(&format!("<path data-nest-instance=\"{n}\" d=\"{}\" fill-rule=\"evenodd\"{dashed}><title>{n}</title></path>\n", path_data_all(&contours), n = escape(&name)));
    }
    out.push_str("</g>\n</svg>\n");
    out
}

/// 🛫️ The SVG bytes.
pub fn serialize_bytes(snapshot: &Nest2dSnapshot) -> Vec<u8> {
    serialize(snapshot).into_bytes()
}
