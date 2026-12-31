//! 📝️ `.nest3d` text: the semio preamble, then one line per record as `keyword` and canonical JSON.

use crate::schema::snapshot::{Container3d, Nest3dSnapshot, Part3d, Placement3d, PlacementKey, Rules3d};
use semio_framework_diagnostic::{TextError, TextSpan};
use semio_framework_pack_json::{from_json_str, to_json_string, JsonMemberPolicy};

/// 📖️ The grammar of this format.
pub const COMPONENT_GRAMMAR_SEMIO: &str = include_str!("📖️.grammar.semio");

/// 🪪️ Envelope id of this document.
pub const NEST3D_ENVELOPE_ID: &str = "nest.nest3d";

fn error(line: usize, message: impl Into<String>) -> TextError {
    TextError::new(semio_framework_value::ValueRefusalKind::InvalidValue, message.into(), TextSpan::at(line as u32, 1))
}

/// 📖️ Parses `.nest3d` text; records are put in canonical order.
pub fn parse_dsl(text: &str) -> Result<Nest3dSnapshot, TextError> {
    let body = store::semio_format::split_text_preamble(text).map_or(text, |(_, rest)| rest);
    let mut document = Nest3dSnapshot::default();
    for (number, line) in body.lines().enumerate().map(|(index, line)| (index + 1, line.trim())).filter(|(_, line)| !line.is_empty()) {
        let (keyword, json) = line.split_once(' ').ok_or_else(|| error(number, "expected `keyword json`"))?;
        let refused = |e: semio_framework_value::ValueError| TextError::from_value_error(e, TextSpan::at(number as u32, 1));
        match keyword {
            "rules" => document.rules = from_json_str::<Rules3d>(json, JsonMemberPolicy::Reject).map_err(refused)?,
            "part" => document.parts.push(from_json_str::<Part3d>(json, JsonMemberPolicy::Reject).map_err(refused)?),
            "container" => document.containers.push(from_json_str::<Container3d>(json, JsonMemberPolicy::Reject).map_err(refused)?),
            "reservation" => document.waiting_reservations.push(from_json_str::<PlacementKey>(json, JsonMemberPolicy::Reject).map_err(refused)?),
            "placement" => document.placements.push(from_json_str::<Placement3d>(json, JsonMemberPolicy::Reject).map_err(refused)?),
            other => return Err(error(number, format!("unknown record `{other}` / unbekannter Datensatz `{other}`"))),
        }
    }
    document.canonicalize();
    Ok(document)
}

/// 🖨️ Prints a document.
pub fn print_dsl(document: &Nest3dSnapshot) -> String {
    let mut body = format!("rules {}\n", to_json_string(&document.rules));
    document.parts.iter().for_each(|row| body.push_str(&format!("part {}\n", to_json_string(row))));
    document.containers.iter().for_each(|row| body.push_str(&format!("container {}\n", to_json_string(row))));
    document.placements.iter().for_each(|row| body.push_str(&format!("placement {}\n", to_json_string(row))));
    document.waiting_reservations.iter().for_each(|row| body.push_str(&format!("reservation {}\n", to_json_string(row))));
    let envelope = store::semio_format::SemioEnvelope::from_envelope_id(NEST3D_ENVELOPE_ID, store::semio_format::Component::Dsl, 1).expect("a valid envelope id");
    store::semio_format::wrap_text(&envelope, &body)
}

impl pack::snapshot::ArtifactDsl for Nest3dSnapshot {
    const EXTENSION: &'static str = "nest3d";
    fn envelope_id() -> &'static str {
        NEST3D_ENVELOPE_ID
    }
    fn parse_dsl(text: &str) -> Result<Self, TextError> {
        parse_dsl(text)
    }
    fn print_dsl(&self) -> String {
        print_dsl(self)
    }
}
