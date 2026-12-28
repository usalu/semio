//! 🔷️ Well-known text of geometries, shared by `.wkt` files and the CSV `wkt` column: `POINT`, `LINESTRING`,
//! `POLYGON`, their `MULTI*` forms and `GEOMETRYCOLLECTION`, with `Z`, `M` and `ZM` (the measure is dropped), `EMPTY`
//! (no geometry) and the `SRID=<code>;` prefix of extended WKT.
//!
//! @see <https://www.ogc.org/standard/sfa/>
use super::shape::{Position, Shape};

/// 🪆️ The deepest `GEOMETRYCOLLECTION` nesting read.
pub const MAX_DEPTH: usize = 8;

/// 🚫️ Why a text is no geometry: the offending geometry, vertex or number.
#[derive(Clone, Debug, PartialEq)]
pub enum WktError {
    Shape(String),
    Vertex(String),
    Number(String),
}

impl std::fmt::Display for WktError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Shape(text) => write!(formatter, "\"{text}\" is not a WKT geometry"),
            Self::Vertex(text) => write!(formatter, "WKT vertex \"{text}\" is not lon lat [alt]"),
            Self::Number(text) => write!(formatter, "\"{text}\" is not a number"),
        }
    }
}

struct Reader<'a> {
    text: &'a str,
    at: usize,
}

impl<'a> Reader<'a> {
    fn space(&mut self) {
        self.at = self.text.len() - self.text[self.at..].trim_start().len();
    }

    fn eat(&mut self, expected: char) -> bool {
        self.space();
        let found = self.text[self.at..].starts_with(expected);
        if found {
            self.at += expected.len_utf8();
        }
        found
    }

    fn word(&mut self) -> &'a str {
        self.space();
        let rest = &self.text[self.at..];
        let length = rest.find(|letter: char| !letter.is_ascii_alphabetic()).unwrap_or(rest.len());
        self.at += length;
        &rest[..length]
    }

    fn excerpt(&self, from: usize) -> String {
        self.text[from..].trim().chars().take(60).collect()
    }

    fn vertex(&mut self, measured_only: bool) -> Result<Position, WktError> {
        self.space();
        let rest = &self.text[self.at..];
        let length = rest.find([',', ')', '(']).unwrap_or(rest.len());
        self.at += length;
        let text = rest[..length].trim();
        let mut position = text.split_whitespace().map(|part| part.parse::<f64>().ok().filter(|value| value.is_finite()).ok_or_else(|| WktError::Number(part.to_string()))).collect::<Result<Vec<_>, _>>()?;
        if !(2..=4).contains(&position.len()) {
            return Err(WktError::Vertex(text.to_string()));
        }
        position.truncate(if measured_only { 2 } else { 3 });
        Ok(position)
    }

    fn list<T>(&mut self, start: usize, mut item: impl FnMut(&mut Self) -> Result<T, WktError>) -> Result<Vec<T>, WktError> {
        if !self.eat('(') {
            return Err(WktError::Shape(self.excerpt(start)));
        }
        let mut items = Vec::new();
        loop {
            items.push(item(self)?);
            if !self.eat(',') {
                break;
            }
        }
        if !self.eat(')') {
            return Err(WktError::Shape(self.excerpt(start)));
        }
        Ok(items)
    }

    fn geometry(&mut self, depth: usize) -> Result<Option<Shape>, WktError> {
        self.space();
        let start = self.at;
        let kind = self.word().to_ascii_uppercase();
        let mut tag = self.word().to_ascii_uppercase();
        let measured_only = tag == "M";
        if matches!(tag.as_str(), "Z" | "M" | "ZM") {
            tag = self.word().to_ascii_uppercase();
        }
        let known = matches!(kind.as_str(), "POINT" | "LINESTRING" | "POLYGON" | "MULTIPOINT" | "MULTILINESTRING" | "MULTIPOLYGON" | "GEOMETRYCOLLECTION");
        if !known || depth > MAX_DEPTH || !(tag.is_empty() || tag == "EMPTY") {
            return Err(WktError::Shape(self.excerpt(start)));
        }
        if tag == "EMPTY" {
            return Ok(None);
        }
        let path = |reader: &mut Self| reader.list(start, |reader| reader.vertex(measured_only));
        let rings = |reader: &mut Self| reader.list(start, path);
        Ok(Some(match kind.as_str() {
            "POINT" => {
                let mut points = path(self)?;
                if points.len() != 1 {
                    return Err(WktError::Shape(self.excerpt(start)));
                }
                Shape::Point(points.remove(0))
            }
            "LINESTRING" => Shape::Line(path(self)?),
            "POLYGON" => Shape::Polygon(rings(self)?),
            "MULTIPOINT" => Shape::MultiPoint(self.list(start, |reader| {
                let wrapped = reader.eat('(');
                let position = reader.vertex(measured_only)?;
                if wrapped && !reader.eat(')') {
                    return Err(WktError::Shape(reader.excerpt(start)));
                }
                Ok(position)
            })?),
            "MULTILINESTRING" => Shape::MultiLine(rings(self)?),
            "MULTIPOLYGON" => Shape::MultiPolygon(self.list(start, rings)?),
            _ => Shape::Collection(self.list(start, |reader| reader.geometry(depth + 1))?.into_iter().flatten().collect()),
        }))
    }
}

/// 🔷️ The one geometry `text` holds, `None` when it is `EMPTY`.
pub fn geometry(text: &str) -> Result<Option<Shape>, WktError> {
    let mut reader = Reader { text, at: 0 };
    let shape = reader.geometry(0)?;
    reader.space();
    if reader.at < text.len() {
        return Err(WktError::Shape(text.trim().chars().take(60).collect()));
    }
    Ok(shape)
}

/// 📄️ The geometries of a `.wkt` file, separated by line breaks or `;`, each with the `SRID` in force.
pub fn geometries(text: &str) -> Result<Vec<(Option<u32>, Shape)>, WktError> {
    let mut reader = Reader { text, at: 0 };
    let (mut found, mut srid) = (Vec::new(), None);
    loop {
        while reader.eat(';') || reader.eat(',') {}
        reader.space();
        if reader.at >= text.len() {
            return Ok(found);
        }
        if text[reader.at..].get(..5).is_some_and(|head| head.eq_ignore_ascii_case("SRID=")) {
            let rest = &text[reader.at + 5..];
            let end = rest.find(';').ok_or_else(|| WktError::Shape(reader.excerpt(reader.at)))?;
            srid = Some(rest[..end].trim().parse().map_err(|_| WktError::Number(rest[..end].trim().to_string()))?);
            reader.at += 5 + end + 1;
        }
        found.extend(reader.geometry(0)?.map(|shape| (srid, shape)));
    }
}

fn vertex_text(position: &[f64]) -> String {
    position.iter().map(f64::to_string).collect::<Vec<_>>().join(" ")
}

fn path_text(path: &[Position]) -> String {
    format!("({})", path.iter().map(|position| vertex_text(position)).collect::<Vec<_>>().join(", "))
}

fn rings_text(rings: &[Vec<Position>]) -> String {
    format!("({})", rings.iter().map(|ring| path_text(ring)).collect::<Vec<_>>().join(", "))
}

/// 📤️ One geometry as well-known text; a third coordinate makes it `Z`.
pub fn text(shape: &Shape) -> String {
    let mut probe = shape.clone();
    let mut high = false;
    probe.for_positions(&mut |position| high |= position.len() > 2);
    probe.for_positions(&mut |position| {
        if high {
            position.resize(3, 0.0);
        }
    });
    let z = if high { " Z" } else { "" };
    match &probe {
        Shape::Point(position) => format!("POINT{z} ({})", vertex_text(position)),
        Shape::MultiPoint(path) => format!("MULTIPOINT{z} {}", path_text(path)),
        Shape::Line(path) => format!("LINESTRING{z} {}", path_text(path)),
        Shape::MultiLine(paths) => format!("MULTILINESTRING{z} {}", rings_text(paths)),
        Shape::Polygon(rings) => format!("POLYGON{z} {}", rings_text(rings)),
        Shape::MultiPolygon(polygons) => format!("MULTIPOLYGON{z} ({})", polygons.iter().map(|rings| rings_text(rings)).collect::<Vec<_>>().join(", ")),
        Shape::Collection(members) => format!("GEOMETRYCOLLECTION{z} ({})", members.iter().map(text).collect::<Vec<_>>().join(", ")),
    }
}
