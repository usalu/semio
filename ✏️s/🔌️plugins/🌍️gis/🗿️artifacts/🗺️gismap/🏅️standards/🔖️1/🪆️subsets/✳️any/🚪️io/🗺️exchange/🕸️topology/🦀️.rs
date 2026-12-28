//! 🕸️ TopoJSON topologies: the arcs, delta-encoded and scaled when the topology is quantized, stitched back into the
//! geometries of its objects.
//!
//! @see <https://github.com/topojson/topojson-specification>
use super::shape::{Position, Shape};
use serde_json::Value;

/// 🧮️ The most positions one topology may expand to; arcs may be referenced any number of times.
pub const MAX_POSITIONS: usize = 1_000_000;
const MAX_DEPTH: usize = 8;

/// 📍️ One geometry of a topology with the id and properties it carries.
pub struct Member<'a> {
    pub id: Option<&'a Value>,
    pub properties: Option<&'a Value>,
    pub shape: Shape,
}

struct Topology {
    arcs: Vec<Vec<Position>>,
    transform: Option<[f64; 4]>,
    left: usize,
}

fn damaged(what: &str) -> String {
    format!("the topology has {what}")
}

fn position(value: &Value) -> Result<Position, String> {
    let position: Option<Vec<f64>> = value.as_array().and_then(|items| items.iter().map(Value::as_f64).collect());
    position.filter(|position| position.len() >= 2).ok_or_else(|| damaged("a position that is not a pair of numbers"))
}

fn items(value: Option<&Value>) -> Result<&Vec<Value>, String> {
    value.and_then(Value::as_array).ok_or_else(|| damaged("a geometry without its list"))
}

impl Topology {
    fn placed(&mut self, mut position: Position) -> Position {
        if let Some([scale_x, scale_y, translate_x, translate_y]) = self.transform {
            position[0] = position[0] * scale_x + translate_x;
            position[1] = position[1] * scale_y + translate_y;
        }
        position
    }

    fn spend(&mut self, positions: usize) -> Result<(), String> {
        self.left = self.left.checked_sub(positions).ok_or_else(|| damaged("more positions than one file may hold"))?;
        Ok(())
    }

    fn line(&mut self, references: &Value) -> Result<Vec<Position>, String> {
        let mut line: Vec<Position> = Vec::new();
        for reference in items(Some(references))? {
            let reference = reference.as_i64().ok_or_else(|| damaged("an arc reference that is not a whole number"))?;
            let index = usize::try_from(if reference < 0 { !reference } else { reference }).map_err(|_| damaged("a missing arc"))?;
            let length = self.arcs.get(index).ok_or_else(|| damaged("a missing arc"))?.len();
            self.spend(length)?;
            let skip = usize::from(!line.is_empty());
            let arc = &self.arcs[index];
            if reference < 0 {
                line.extend(arc.iter().rev().skip(skip).cloned());
            } else {
                line.extend(arc.iter().skip(skip).cloned());
            }
        }
        Ok(line)
    }

    fn lines(&mut self, references: &Value) -> Result<Vec<Vec<Position>>, String> {
        items(Some(references))?.iter().map(|line| self.line(line)).collect()
    }

    fn members<'a>(&mut self, geometry: &'a Value, depth: usize, found: &mut Vec<Member<'a>>) -> Result<(), String> {
        let kind = geometry.get("type");
        if kind.and_then(Value::as_str) == Some("GeometryCollection") {
            if depth >= MAX_DEPTH {
                return Err(damaged("collections nested too deeply"));
            }
            return items(geometry.get("geometries"))?.iter().try_for_each(|member| self.members(member, depth + 1, found));
        }
        let Some(kind) = kind.and_then(Value::as_str) else { return Ok(()) };
        let arcs = || geometry.get("arcs").ok_or_else(|| damaged("a geometry without arcs"));
        let shape = match kind {
            "Point" => {
                self.spend(1)?;
                Shape::Point(self.placed(position(geometry.get("coordinates").ok_or_else(|| damaged("a point without coordinates"))?)?))
            }
            "MultiPoint" => {
                let points = items(geometry.get("coordinates"))?;
                self.spend(points.len())?;
                Shape::MultiPoint(points.iter().map(|point| position(point).map(|point| self.placed(point))).collect::<Result<_, _>>()?)
            }
            "LineString" => Shape::Line(self.line(arcs()?)?),
            "MultiLineString" => Shape::MultiLine(self.lines(arcs()?)?),
            "Polygon" => Shape::Polygon(self.lines(arcs()?)?),
            "MultiPolygon" => Shape::MultiPolygon(items(Some(arcs()?))?.iter().map(|rings| self.lines(rings)).collect::<Result<_, _>>()?),
            _ => return Err(damaged("an unknown geometry type")),
        };
        found.push(Member { id: geometry.get("id"), properties: geometry.get("properties"), shape });
        Ok(())
    }
}

/// 📥️ Every geometry of every object of a `Topology` document.
pub fn members(document: &Value) -> Result<Vec<Member<'_>>, String> {
    if document.get("type").and_then(Value::as_str) != Some("Topology") {
        return Err(damaged("no type Topology"));
    }
    let transform = match document.get("transform") {
        None => None,
        Some(transform) => {
            let (scale, translate) = (position(transform.get("scale").unwrap_or(&Value::Null))?, position(transform.get("translate").unwrap_or(&Value::Null))?);
            Some([scale[0], scale[1], translate[0], translate[1]])
        }
    };
    let mut topology = Topology { arcs: Vec::new(), transform, left: MAX_POSITIONS };
    for arc in items(document.get("arcs"))? {
        let (mut x, mut y) = (0.0, 0.0);
        let mut positions = Vec::new();
        for point in items(Some(arc))? {
            let mut point = position(point)?;
            if transform.is_some() {
                x += point[0];
                y += point[1];
                (point[0], point[1]) = (x, y);
            }
            positions.push(topology.placed(point));
        }
        topology.arcs.push(positions);
    }
    let objects = document.get("objects").and_then(Value::as_object).ok_or_else(|| damaged("no objects"))?;
    let mut found = Vec::new();
    for object in objects.values() {
        topology.members(object, 0, &mut found)?;
    }
    Ok(found)
}
