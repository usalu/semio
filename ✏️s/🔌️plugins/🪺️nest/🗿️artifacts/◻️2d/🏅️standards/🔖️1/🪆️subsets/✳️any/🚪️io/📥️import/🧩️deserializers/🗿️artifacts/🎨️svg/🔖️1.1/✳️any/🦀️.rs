//! 📥️ SVG 1.1 → parts and stock. Layers (`inkscape:label`, `data-layer` or group id) name the role, containment
//! makes holes, `data-nest-*` definitions round-trip every attribute.
//! 📎 https://www.w3.org/TR/SVG11/

use super::assembly::{assemble, checked_part, checked_stock, finish, role_of, Drawing, Ids, ImportOptions, Imported, Role};
use super::error::{InterchangeError, Refusal, Warning, Watch};
use super::fields::{parse_path, set_part_field, set_stock_field, PART_FIELDS};
use super::geometry::{arc, line, map_contour, parse_number, Affine, Chain};
use super::xml::{parse, Element};
use crate::schema::snapshot::{Nest2dContour, Nest2dQualityZone, Nest2dRectangle, Nest2dStock, Nest2dStockOutline, Nest2dZone, Nest2dZoneKind};

const PIXEL: f64 = 25.4 / 96.0;

fn length_mm(text: &str) -> Result<Option<(f64, bool)>, InterchangeError> {
    let text = text.trim();
    if text.ends_with('%') {
        return Ok(None);
    }
    for (unit, factor) in [("mm", 1.0), ("cm", 10.0), ("in", 25.4), ("pt", 25.4 / 72.0), ("pc", 25.4 / 6.0), ("px", PIXEL), ("Q", 0.25)] {
        if let Some(value) = text.strip_suffix(unit) {
            return Ok(Some((parse_number(value)? * factor, unit != "px")));
        }
    }
    if text.ends_with(char::is_alphabetic) {
        return Err(InterchangeError::new(Refusal::UnsupportedUnit, text));
    }
    Ok(Some((parse_number(text)? * PIXEL, false)))
}

fn document_scale(root: &Element, options: &ImportOptions, imported: &mut Imported) -> Result<f64, InterchangeError> {
    if let Some(scale) = options.millimetres_per_unit {
        return Ok(scale);
    }
    let width = root.attribute("width").map(length_mm).transpose()?.flatten();
    let height = root.attribute("height").map(length_mm).transpose()?.flatten();
    let view = root.attribute("viewBox").map(|v| numbers(v)).transpose()?;
    if !width.is_some_and(|w| w.1) && !height.is_some_and(|h| h.1) {
        imported.warn(Warning::UnitAssumed);
    }
    let Some(view) = view else { return Ok(PIXEL) };
    let [_, _, w, h] = view[..] else { return Err(InterchangeError::new(Refusal::Malformed, "viewBox")) };
    if w <= 0.0 || h <= 0.0 {
        return Err(InterchangeError::new(Refusal::InvalidValue, "viewBox"));
    }
    Ok(match (width, height) {
        (Some(a), Some(b)) => (a.0 / w).min(b.0 / h),
        (Some(a), None) => a.0 / w,
        (None, Some(b)) => b.0 / h,
        (None, None) => PIXEL,
    })
}

fn numbers(text: &str) -> Result<Vec<f64>, InterchangeError> {
    text.split(|c: char| c.is_whitespace() || c == ',').filter(|s| !s.is_empty()).map(parse_number).collect()
}

/// 🔀️ The map of a `transform` attribute.
pub fn transform(text: &str) -> Result<Affine, InterchangeError> {
    let mut map = Affine::IDENTITY;
    let mut rest = text.trim();
    let bad = || InterchangeError::new(Refusal::UnsupportedTransform, text);
    while !rest.is_empty() {
        let open = rest.find('(').ok_or_else(bad)?;
        let close = rest.find(')').filter(|c| *c > open).ok_or_else(bad)?;
        let values = numbers(&rest[open + 1..close])?;
        let step = match (rest[..open].trim(), values[..].len(), &values[..]) {
            ("matrix", 6, v) => Affine([v[0], v[1], v[2], v[3], v[4], v[5]]),
            ("translate", 1 | 2, v) => Affine::translate(v[0], v.get(1).copied().unwrap_or(0.0)),
            ("scale", 1 | 2, v) => Affine::scale(v[0], v.get(1).copied().unwrap_or(v[0])),
            ("rotate", 1, v) => Affine::rotate(v[0]),
            ("rotate", 3, v) => Affine::translate(v[1], v[2]).after(&Affine::rotate(v[0]).after(&Affine::translate(-v[1], -v[2]))),
            ("skewX", 1, v) => Affine([1.0, 0.0, v[0].to_radians().tan(), 1.0, 0.0, 0.0]),
            ("skewY", 1, v) => Affine([1.0, v[0].to_radians().tan(), 0.0, 1.0, 0.0, 0.0]),
            _ => return Err(bad()),
        };
        map = map.after(&step);
        rest = rest[close + 1..].trim_start_matches([' ', ',', '\n', '\t', '\r']);
    }
    Ok(map)
}

fn attribute_number(element: &Element, name: &str) -> Result<f64, InterchangeError> {
    match element.attribute(name) {
        None => Ok(0.0),
        Some(v) => match length_mm(v)? {
            Some(_) => parse_number(v.trim().trim_end_matches(char::is_alphabetic)),
            None => Err(InterchangeError::new(Refusal::UnsupportedUnit, v).at(element.line)),
        },
    }
}

fn ellipse(cx: f64, cy: f64, rx: f64, ry: f64) -> Vec<(Chain, bool)> {
    if rx <= 0.0 || ry <= 0.0 {
        return Vec::new();
    }
    let mut segments = Vec::new();
    if rx == ry {
        segments.extend([arc([cx - rx, cy], 1.0), arc([cx + rx, cy], 1.0)]);
    } else {
        segments.extend(super::geometry::ellipse_cubics([cx, cy], [rx, 0.0], [0.0, ry], 0.0, std::f64::consts::TAU));
    }
    vec![(Chain { start: [cx + rx, cy], segments }, true)]
}

fn shape(element: &Element, name: &str) -> Result<Option<Vec<(Chain, bool)>>, InterchangeError> {
    let n = |a: &str| attribute_number(element, a);
    Ok(Some(match name {
        "path" => parse_path(element.attribute("d").unwrap_or_default()).map_err(|e| e.at(element.line))?,
        "circle" => ellipse(n("cx")?, n("cy")?, n("r")?, n("r")?),
        "ellipse" => ellipse(n("cx")?, n("cy")?, n("rx")?, n("ry")?),
        "line" => vec![(Chain { start: [n("x1")?, n("y1")?], segments: vec![line([n("x2")?, n("y2")?])] }, false)],
        "polygon" | "polyline" => {
            let values = numbers(element.attribute("points").unwrap_or_default())?;
            if values.len() % 2 != 0 {
                return Err(InterchangeError::new(Refusal::Malformed, "points").at(element.line));
            }
            let mut points = values.chunks(2).map(|p| [p[0], p[1]]);
            let Some(start) = points.next() else { return Ok(Some(Vec::new())) };
            vec![(Chain { start, segments: points.map(line).collect() }, name == "polygon")]
        }
        "rect" => {
            let (x, y, w, h) = (n("x")?, n("y")?, n("width")?, n("height")?);
            if w <= 0.0 || h <= 0.0 {
                return Ok(Some(Vec::new()));
            }
            let (mut rx, mut ry) = (n("rx")?, n("ry")?);
            rx = if element.attribute("rx").is_none() { ry } else { rx };
            ry = if element.attribute("ry").is_none() { rx } else { ry };
            (rx, ry) = (rx.min(w / 2.0), ry.min(h / 2.0));
            let d = if rx > 0.0 && ry > 0.0 {
                format!("M {} {y} H {} A {rx} {ry} 0 0 1 {} {} V {} A {rx} {ry} 0 0 1 {} {} H {} A {rx} {ry} 0 0 1 {x} {} V {} A {rx} {ry} 0 0 1 {} {y} Z", x + rx, x + w - rx, x + w, y + ry, y + h - ry, x + w - rx, y + h, x + rx, y + h - ry, y + ry, x + rx)
            } else {
                format!("M {x} {y} H {} V {} H {x} Z", x + w, y + h)
            };
            parse_path(&d)?
        }
        _ => return Ok(None),
    }))
}

fn local(element: &Element) -> &str {
    element.name.strip_prefix("svg:").unwrap_or(&element.name)
}

fn is_hidden(element: &Element) -> bool {
    let style: String = element.attribute("style").unwrap_or_default().split_whitespace().collect();
    element.attribute("display") == Some("none") || element.attribute("visibility") == Some("hidden") || style.contains("display:none") || style.contains("visibility:hidden")
}

fn is_nest(element: &Element) -> bool {
    ["data-nest-part", "data-nest-stock", "data-nest-instance"].iter().any(|a| element.attribute(a).is_some())
}

struct Walk<'a> {
    drawing: Drawing,
    imported: &'a mut Imported,
    watch: Watch<'a>,
    done: usize,
    total: usize,
}

impl Walk<'_> {
    fn element(&mut self, element: &Element, map: &Affine, role: Role) -> Result<(), InterchangeError> {
        self.done += 1;
        super::error::advance(&mut *self.watch, self.done, self.total)?;
        let name = local(element);
        if is_hidden(element) || is_nest(element) || element.name.contains(':') && !element.name.starts_with("svg:") {
            return Ok(());
        }
        let map = match element.attribute("transform") {
            Some(t) => map.after(&transform(t).map_err(|e| e.at(element.line))?),
            None => *map,
        };
        let layer = element.attribute("data-layer").or_else(|| (element.attribute("inkscape:groupmode") == Some("layer")).then(|| element.attribute("inkscape:label")).flatten()).or_else(|| (name == "g").then(|| element.attribute("id")).flatten());
        let role = match layer.map(role_of) {
            Some(found) if found != Role::Part => found,
            _ => element.attribute("class").map(role_of).filter(|r| *r != Role::Part).unwrap_or(role),
        };
        match name {
            "svg" | "g" | "a" => {
                if name == "svg" && self.done > 1 {
                    return Err(InterchangeError::new(Refusal::UnsupportedElement, "nested svg").at(element.line));
                }
                for child in &element.children {
                    self.element(child, &map, role)?;
                }
            }
            "defs" | "metadata" | "style" | "title" | "desc" | "clipPath" | "mask" | "marker" | "pattern" | "symbol" | "linearGradient" | "radialGradient" | "filter" => {}
            "text" | "image" => self.imported.warn(Warning::Ignored(name.to_string())),
            _ => match shape(element, name)? {
                Some(subpaths) => {
                    let id = element.attribute("id");
                    for (chain, closed) in subpaths {
                        let mapped = map_contour(&map, &Nest2dContour { start: chain.start, segments: chain.segments });
                        let closed = closed || mapped.segments.last().is_some_and(|s| super::geometry::distance(s.to(), mapped.start) <= super::geometry::JOIN_TOLERANCE);
                        self.drawing.add(role, Chain { start: mapped.start, segments: mapped.segments }, closed, id);
                    }
                }
                None => return Err(InterchangeError::new(Refusal::UnsupportedElement, element.name.as_str()).at(element.line)),
            },
        }
        Ok(())
    }
}

fn contours(element: &Element) -> Result<Vec<Nest2dContour>, InterchangeError> {
    Ok(parse_path(element.attribute("d").unwrap_or_default()).map_err(|e| e.at(element.line))?.into_iter().map(|(chain, _)| chain.close()).collect())
}

fn data_name(attribute: &str) -> Option<String> {
    attribute.strip_prefix("data-").map(|a| a.replace('-', "_"))
}

fn definition(element: &Element, options: &ImportOptions, ids: &mut Ids, imported: &mut Imported) -> Result<(), InterchangeError> {
    if let Some(id) = element.attribute("data-nest-part") {
        let mut part = options.part();
        part.id = id.to_string();
        for (name, value) in &element.attributes {
            if let Some(field) = data_name(name).filter(|f| PART_FIELDS.contains(&f.as_str())) {
                set_part_field(&mut part, &field, value).map_err(|e| e.at(element.line))?;
            }
        }
        let mut all = contours(element)?.into_iter();
        part.outline = all.next().ok_or_else(|| InterchangeError::new(Refusal::DegenerateContour, id).at(element.line))?;
        part.holes = all.collect();
        ids.reserve(&part.id)?;
        imported.parts.push(checked_part(part).map_err(|e| e.at(element.line))?);
    } else if let Some(id) = element.attribute("data-nest-stock") {
        let mut stock = Nest2dStock { id: id.to_string(), quantity: 1, ..Nest2dStock::default() };
        for (name, value) in &element.attributes {
            if let Some(field) = data_name(name) {
                set_stock_field(&mut stock, &field, value).map_err(|e| e.at(element.line))?;
            }
        }
        for child in &element.children {
            match (child.attribute("data-nest-role"), child.attribute("data-nest-zone")) {
                (Some("outline"), _) => {
                    let outline = contours(child)?.into_iter().next().ok_or_else(|| InterchangeError::new(Refusal::DegenerateContour, id).at(child.line))?;
                    stock.outline = match element.attribute("data-outline") {
                        Some("rectangle") => {
                            let size = |a: &str| parse_number(child.attribute(a).unwrap_or_default());
                            Nest2dStockOutline::Rectangle(Nest2dRectangle { width: size("data-width")?, height: size("data-height")? })
                        }
                        _ => Nest2dStockOutline::Contour(outline),
                    };
                }
                (Some("hole"), _) => stock.holes.extend(contours(child)?),
                (_, Some(zone)) => {
                    let kind = match child.attribute("data-zone-kind").and_then(|k| k.strip_prefix("quality:")) {
                        Some(grade) => Nest2dZoneKind::Quality(Nest2dQualityZone { grade: super::fields::parse_integer(grade, "grade")? }),
                        None => Nest2dZoneKind::Defect,
                    };
                    let outline = contours(child)?.into_iter().next().ok_or_else(|| InterchangeError::new(Refusal::DegenerateContour, zone).at(child.line))?;
                    stock.zones.push(Nest2dZone { id: zone.to_string(), kind, outline });
                }
                _ => {}
            }
        }
        ids.reserve(&stock.id)?;
        imported.stock.push(checked_stock(stock).map_err(|e| e.at(element.line))?);
    }
    Ok(())
}

fn definitions(element: &Element, options: &ImportOptions, ids: &mut Ids, imported: &mut Imported) -> Result<usize, InterchangeError> {
    definition(element, options, ids, imported)?;
    let mut count = 1;
    for child in &element.children {
        count += definitions(child, options, ids, imported)?;
    }
    Ok(count)
}

/// 🛬️ Reads an SVG document; loose geometry is flipped to y up and scaled to millimetres.
pub fn deserialize(text: &str, options: &ImportOptions, watch: Watch<'_>) -> Result<Imported, InterchangeError> {
    let root = parse(text)?;
    if local(&root) != "svg" {
        return Err(InterchangeError::new(Refusal::Malformed, "root element is not svg"));
    }
    let mut imported = Imported::default();
    let mut ids = Ids::default();
    let total = definitions(&root, options, &mut ids, &mut imported)?;
    let scale = document_scale(&root, options, &mut imported)?;
    let mut walk = Walk { drawing: Drawing::default(), imported: &mut imported, watch: &mut *watch, done: 0, total };
    walk.element(&root, &Affine::scale(scale, -scale), Role::Part)?;
    let drawing = walk.drawing;
    assemble(drawing, options, &mut ids, &mut imported, watch)?;
    finish(imported)
}

/// 🛬️ Reads SVG bytes.
pub fn deserialize_bytes(bytes: &[u8], options: &ImportOptions, watch: Watch<'_>) -> Result<Imported, InterchangeError> {
    let text = std::str::from_utf8(bytes).map_err(|e| InterchangeError::new(Refusal::Encoding, e.to_string()))?;
    deserialize(text, options, watch)
}
