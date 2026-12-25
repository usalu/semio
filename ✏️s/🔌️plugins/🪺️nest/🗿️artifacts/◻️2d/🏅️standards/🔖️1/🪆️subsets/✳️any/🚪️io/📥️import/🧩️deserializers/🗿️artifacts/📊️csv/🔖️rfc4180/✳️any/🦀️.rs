//! 📥️ CSV part list → parts. Columns are matched by header name (English or German) in any order; `;` separated
//! files use the decimal comma.
//! 📎 https://www.rfc-editor.org/rfc/rfc4180

use super::assembly::{checked_part, finish, Ids, ImportOptions, Imported};
use super::error::{advance, InterchangeError, Refusal, Warning, Watch};
use super::fields::{parse_path, set_part_field, PART_FIELDS};
use super::geometry::{line, parse_number};
use crate::schema::snapshot::Nest2dContour;

/// 🧾️ The records of a CSV text with their first line numbers; blank lines are skipped.
pub fn records(text: &str, delimiter: char) -> Result<Vec<(usize, Vec<String>)>, InterchangeError> {
    let mut out = Vec::new();
    let mut record: Vec<String> = Vec::new();
    let mut field = String::new();
    let (mut quoted, mut was_quoted) = (false, false);
    let (mut row, mut first) = (1, 1);
    let mut chars = text.chars().peekable();
    let bad = |what: &str, row: usize| InterchangeError::new(Refusal::Malformed, what.to_string()).at(row);
    loop {
        let next = chars.next();
        if quoted {
            match next {
                None => return Err(bad("unterminated quote", first)),
                Some('"') if chars.peek() == Some(&'"') => {
                    chars.next();
                    field.push('"');
                }
                Some('"') => quoted = false,
                Some(c) => {
                    row += usize::from(c == '\n');
                    field.push(c);
                }
            }
            continue;
        }
        match next {
            Some('"') if field.is_empty() && !was_quoted => (quoted, was_quoted) = (true, true),
            Some('"') => return Err(bad("quote inside a field", row)),
            Some(c) if c == delimiter => {
                record.push(std::mem::take(&mut field));
                was_quoted = false;
            }
            Some('\r') if chars.peek() == Some(&'\n') => {}
            Some('\n') | None => {
                record.push(std::mem::take(&mut field));
                if record.len() > 1 || !record[0].trim().is_empty() {
                    out.push((first, std::mem::take(&mut record)));
                }
                record.clear();
                was_quoted = false;
                row += 1;
                first = row;
                if next.is_none() {
                    return Ok(out);
                }
            }
            Some(c) if was_quoted => return Err(bad(&format!("{c} after a closing quote"), row)),
            Some(c) => field.push(c),
        }
    }
}

fn column(name: &str) -> Option<&'static str> {
    let name = name.trim().to_lowercase().replace([' ', '-'], "_");
    let alias = match name.as_str() {
        "bezeichnung" | "name" => "label",
        "menge" | "anzahl" | "stückzahl" | "qty" => "quantity",
        "priorität" => "priority",
        "wert" => "value",
        "ausrichtung" | "drehung" => "orientation",
        "spiegelbar" => "mirrorable",
        "faserrichtung" => "grain_degrees",
        "werkstoff" => "material",
        "dicke" | "stärke" => "thickness",
        "abstand" => "spacing",
        "erlaubtes_material" => "allowed_stock",
        "gruppe" => "group",
        "mindestgüte" | "mindestklasse" => "minimum_grade",
        "breite" => "width",
        "höhe" => "height",
        "kontur" => "outline",
        "löcher" => "holes",
        other => other,
    };
    PART_FIELDS.iter().copied().chain(["width", "height", "outline", "holes"]).find(|f| *f == alias)
}

fn contours(data: &str) -> Result<Vec<Nest2dContour>, InterchangeError> {
    Ok(parse_path(data)?.into_iter().map(|(chain, _)| chain.close()).collect())
}

/// 🛬️ Reads a part list; a row has an `outline` or a `width` and `height`.
pub fn deserialize(text: &str, options: &ImportOptions, watch: Watch<'_>) -> Result<Imported, InterchangeError> {
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    let head = text.lines().next().unwrap_or_default();
    let delimiter = if head.matches(';').count() > head.matches(',').count() { ';' } else { ',' };
    let rows = records(text, delimiter)?;
    let Some(((_, header), rows)) = rows.split_first() else {
        return Err(InterchangeError::new(Refusal::Empty, "no header"));
    };
    let mut imported = Imported::default();
    let columns: Vec<Option<&str>> = header.iter().map(|h| column(h)).collect();
    for (name, found) in header.iter().zip(&columns) {
        if found.is_none() {
            imported.warn(Warning::UnknownColumn(name.clone()));
        }
    }
    let has = |name: &str| columns.contains(&Some(name));
    if !has("outline") && !(has("width") && has("height")) {
        return Err(InterchangeError::new(Refusal::MissingColumn, "outline | width, height").at(1));
    }
    let mut ids = Ids::default();
    for (_, row) in rows {
        if let Some(index) = columns.iter().position(|c| *c == Some("id")) {
            if let Some(id) = row.get(index).map(|v| v.trim()).filter(|v| !v.is_empty()) {
                ids.reserve(id)?;
            }
        }
    }
    for (index, (at, row)) in rows.iter().enumerate() {
        advance(&mut *watch, index, rows.len())?;
        if row.len() != header.len() {
            return Err(InterchangeError::new(Refusal::Malformed, format!("{} fields, header has {}", row.len(), header.len())).at(*at));
        }
        let get = |name: &str| columns.iter().position(|c| *c == Some(name)).map(|i| row[i].trim()).unwrap_or_default();
        let decimal = |v: &str| if delimiter == ';' { v.replace(',', ".") } else { v.to_string() };
        let mut part = options.part();
        for field in PART_FIELDS {
            let numeric = matches!(field, "value" | "grain_degrees" | "thickness" | "spacing");
            let value = if numeric { decimal(get(field)) } else { get(field).to_string() };
            set_part_field(&mut part, field, &value).map_err(|e| e.at(*at))?;
        }
        if part.id.is_empty() {
            part.id = ids.take(None, "part");
        }
        let mut outline = contours(get("outline")).map_err(|e| e.at(*at))?.into_iter();
        part.outline = match outline.next() {
            Some(first) => first,
            None => {
                let (w, h) = (parse_number(&decimal(get("width"))).map_err(|e| e.at(*at))?, parse_number(&decimal(get("height"))).map_err(|e| e.at(*at))?);
                if w <= 0.0 || h <= 0.0 {
                    return Err(InterchangeError::new(Refusal::InvalidValue, "width, height").at(*at));
                }
                Nest2dContour { start: [0.0, 0.0], segments: vec![line([w, 0.0]), line([w, h]), line([0.0, h])] }
            }
        };
        part.holes = outline.collect();
        part.holes.extend(contours(get("holes")).map_err(|e| e.at(*at))?);
        imported.parts.push(checked_part(part).map_err(|e| e.at(*at))?);
    }
    advance(watch, rows.len(), rows.len())?;
    finish(imported)
}

/// 🛬️ Reads CSV bytes.
pub fn deserialize_bytes(bytes: &[u8], options: &ImportOptions, watch: Watch<'_>) -> Result<Imported, InterchangeError> {
    let text = std::str::from_utf8(bytes).map_err(|e| InterchangeError::new(Refusal::Encoding, e.to_string()))?;
    deserialize(text, options, watch)
}
