//! 📜️ The `.nest2d` text document: rules, one row per part and stock piece and one explicit row per placement.
//! Nested records (contours, zones, orientations) travel as the engine's schema-less value literal.

use crate::schema::snapshot::*;
use semio_framework_value::{DslValue, FromValue, ToValue, ValueError, ValueRefusalKind};

//#region 📖️SemioGrammar
/// 📖️ Normative handcrafted text grammar for this facet (`dialect grammar`).
pub const COMPONENT_GRAMMAR_SEMIO: &str = include_str!("📖️.grammar.semio");
/// 📍️ The grammar's module path.
pub const COMPONENT_GRAMMAR_PATH: &str = concat!(module_path!(), "::📖️.grammar.semio");
//#endregion 📖️SemioGrammar

//#region 🔖️DslMirror
/// 🧩️ One record row: its id and every other member.
#[derive(Clone, Debug, PartialEq, semio_framework_dsl_record_derive::DslRecord)]
pub struct Nest2dRecordRowDsl {
    pub id: String,
    pub spec: DslValue,
}

impl Default for Nest2dRecordRowDsl {
    fn default() -> Self {
        Self { id: String::new(), spec: DslValue::Null }
    }
}

/// 📌️ One placement row.
#[derive(Clone, Debug, Default, PartialEq, semio_framework_dsl_record_derive::DslRecord)]
pub struct Nest2dPlacementRowDsl {
    pub part_id: String,
    pub copy: u64,
    pub stock_id: String,
    pub stock_copy: u64,
    pub x: f64,
    pub y: f64,
    pub angle: f64,
    pub mirrored: bool,
    pub pinned: bool,
}

/// 📜️ The line layout of a whole document.
#[derive(Clone, Debug, PartialEq, semio_framework_dsl_record_derive::DslRecord)]
#[dsl(id = "nest.nest2d", layout = "lines")]
pub struct Nest2dSnapshotDsl {
    pub rules: DslValue,
    #[dsl(table)]
    pub parts: Vec<Nest2dRecordRowDsl>,
    #[dsl(table)]
    pub stock: Vec<Nest2dRecordRowDsl>,
    #[dsl(table)]
    pub placements: Vec<Nest2dPlacementRowDsl>,
    pub linear_result: DslValue,
    pub linear_stage: DslValue,
    pub waiting_reservations: DslValue,
}

impl Default for Nest2dSnapshotDsl {
    fn default() -> Self {
        Self { rules: Nest2dRules::default().to_value(), parts: Vec::new(), stock: Vec::new(), placements: Vec::new(), linear_result: DslValue::Null, linear_stage: DslValue::Null, waiting_reservations: Vec::<Nest2dInstanceKey>::new().to_value() }
    }
}
//#endregion 🔖️DslMirror

fn invalid(message: impl Into<String>) -> ValueError {
    ValueError::new(ValueRefusalKind::InvalidValue, message)
}

/// ✂️ Splits a record value into its id and the remaining members.
pub(crate) fn row_of(value: DslValue) -> Result<Nest2dRecordRowDsl, ValueError> {
    let DslValue::Object(mut members) = value else { return Err(invalid("a nest2d row must be an object / eine nest2d-Zeile muss ein Objekt sein")) };
    let position = members.iter().position(|(name, _)| name == "id").ok_or_else(|| invalid("a nest2d row needs an id / eine nest2d-Zeile braucht eine Id"))?;
    let (_, DslValue::String(id)) = members.remove(position) else { return Err(invalid("a nest2d id is text / eine nest2d-Id ist Text")) };
    Ok(Nest2dRecordRowDsl { id, spec: DslValue::Object(members) })
}

/// 🔗️ Rejoins a row into the record value.
pub(crate) fn value_of(row: Nest2dRecordRowDsl) -> Result<DslValue, ValueError> {
    let DslValue::Object(mut members) = row.spec else { return Err(invalid("a nest2d row must be an object / eine nest2d-Zeile muss ein Objekt sein")) };
    if members.iter().any(|(name, _)| name == "id") {
        return Err(invalid("a nest2d row carries its id once / eine nest2d-Zeile führt ihre Id einmal"));
    }
    members.insert(0, ("id".to_string(), DslValue::String(row.id)));
    Ok(DslValue::Object(members))
}

/// 📌️ The row of one placement.
pub(crate) fn placement_row(placement: &Nest2dPlacement) -> Nest2dPlacementRowDsl {
    Nest2dPlacementRowDsl {
        part_id: placement.part_id.clone(),
        copy: u64::from(placement.copy),
        stock_id: placement.stock_id.clone(),
        stock_copy: u64::from(placement.stock_copy),
        x: placement.pose.x,
        y: placement.pose.y,
        angle: placement.pose.angle,
        mirrored: placement.pose.mirrored,
        pinned: placement.pinned,
    }
}

/// 📌️ The placement of one row.
pub(crate) fn placement_of_row(row: Nest2dPlacementRowDsl) -> Result<Nest2dPlacement, ValueError> {
    let word = |value: u64| u32::try_from(value).map_err(|_| invalid("a nest2d copy exceeds 32 bit / eine nest2d-Kopie überschreitet 32 Bit"));
    Ok(Nest2dPlacement {
        part_id: row.part_id,
        copy: word(row.copy)?,
        stock_id: row.stock_id,
        stock_copy: word(row.stock_copy)?,
        pose: Nest2dPose { x: row.x, y: row.y, angle: row.angle, mirrored: row.mirrored },
        pinned: row.pinned,
    })
}

/// 📤️ The text twin of a document.
pub(crate) fn to_dsl(document: &Nest2dSnapshot) -> Result<Nest2dSnapshotDsl, ValueError> {
    Ok(Nest2dSnapshotDsl {
        rules: document.rules.to_value(),
        parts: document.parts.iter().map(|part| row_of(part.to_value())).collect::<Result<_, _>>()?,
        stock: document.stock.iter().map(|stock| row_of(stock.to_value())).collect::<Result<_, _>>()?,
        placements: document.placements.iter().map(placement_row).collect(),
        linear_result: document.linear_result.to_value(),
        linear_stage: document.linear_stage.to_value(),
        waiting_reservations: document.waiting_reservations.to_value(),
    })
}

/// ✅️ Refuses a decoded document that breaks an invariant.
pub(crate) fn admit(document: Nest2dSnapshot) -> Result<Nest2dSnapshot, ValueError> {
    validate_snapshot(&document).map_err(|refusal| invalid(refusal.to_string()))?;
    Ok(document)
}

/// 📥️ The document of a text twin.
pub(crate) fn from_dsl(parsed: Nest2dSnapshotDsl) -> Result<Nest2dSnapshot, ValueError> {
    admit(Nest2dSnapshot {
        rules: Nest2dRules::from_value(parsed.rules)?,
        parts: parsed.parts.into_iter().map(|row| Nest2dPart::from_value(value_of(row)?)).collect::<Result<_, _>>()?,
        stock: parsed.stock.into_iter().map(|row| Nest2dStock::from_value(value_of(row)?)).collect::<Result<_, _>>()?,
        placements: parsed.placements.into_iter().map(placement_of_row).collect::<Result<_, _>>()?,
        linear_result: Option::<Nest2dStoredLinearResult>::from_value(parsed.linear_result)?,
        linear_stage: Option::<Nest2dLinearResultStage>::from_value(parsed.linear_stage)?,
        waiting_reservations: Vec::<Nest2dInstanceKey>::from_value(parsed.waiting_reservations)?,
    })
}

fn text_error(error: ValueError) -> semio_framework_diagnostic::TextError {
    semio_framework_diagnostic::TextError::from_value_error(error, semio_framework_diagnostic::TextSpan::at(1, 1))
}

//#region 🔖️HandcraftedArtifactCodecs
impl pack::snapshot::ArtifactDsl for Nest2dSnapshotDsl {
    const EXTENSION: &'static str = "nest2d";

    fn envelope_id() -> &'static str {
        "nest.nest2d"
    }

    fn parse_dsl(text: &str) -> Result<Self, semio_framework_diagnostic::TextError> {
        let body = match store::semio_format::split_text_preamble(text) {
            Ok((_, rest)) => rest,
            Err(_) => text,
        };
        if body.trim().is_empty() {
            return Ok(Self::default());
        }
        let record = semio_framework_dsl_record::parse(body, &Self::__dsl_spec(), &semio_framework_dsl_record::ParseOptions { limits: semio_framework_diagnostic::Limits::default(), mode: semio_framework_dsl_record::SourceMode::Document })?;
        Self::__dsl_from_record(&record)
    }

    fn print_dsl(&self) -> String {
        let body = semio_framework_dsl_record::print(&self.__dsl_to_record(), &Self::__dsl_spec(), semio_framework_dsl_record::JoinMode::Document);
        let envelope = store::semio_format::SemioEnvelope::from_envelope_id(<Self as pack::snapshot::ArtifactDsl>::envelope_id(), store::semio_format::Component::Dsl, 1).expect("valid envelope_id");
        store::semio_format::wrap_text(&envelope, &body)
    }
}

impl pack::snapshot::ArtifactDsl for Nest2dSnapshot {
    const EXTENSION: &'static str = "nest2d";

    fn envelope_id() -> &'static str {
        "nest.nest2d"
    }

    fn parse_dsl(text: &str) -> Result<Self, semio_framework_diagnostic::TextError> {
        from_dsl(<Nest2dSnapshotDsl as pack::snapshot::ArtifactDsl>::parse_dsl(text)?).map_err(text_error)
    }

    fn print_dsl(&self) -> String {
        pack::snapshot::ArtifactDsl::print_dsl(&to_dsl(self).expect("a record value always carries its id"))
    }
}
//#endregion 🔖️HandcraftedArtifactCodecs

/// 📖️ Parses `.nest2d` text into a document.
pub fn parse_dsl(text: &str) -> Result<Nest2dSnapshot, semio_framework_diagnostic::TextError> {
    <Nest2dSnapshot as pack::snapshot::ArtifactDsl>::parse_dsl(text)
}

/// 🖨️ Prints a document as `.nest2d` text.
pub fn print_dsl(document: &Nest2dSnapshot) -> String {
    pack::snapshot::ArtifactDsl::print_dsl(document)
}

#[path = "🛬️native/🦀️.rs"]
mod controlled_native;
pub(crate) use controlled_native::{construct, decode_sqlite_snapshot_native, encode_sqlite_snapshot_native, project};
