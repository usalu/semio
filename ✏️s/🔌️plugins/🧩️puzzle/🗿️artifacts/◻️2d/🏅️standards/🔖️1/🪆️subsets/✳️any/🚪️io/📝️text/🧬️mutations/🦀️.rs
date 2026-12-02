//! ⚡️ Puzzle2d artifact — OpText/OpBinary codecs + grammar for `Puzzle2dMutation`.

use crate::standards::v1::subsets::any::schema::mutations::inverse_puzzle2d_mutation;
use crate::standards::v1::subsets::any::schema::mutations::Puzzle2dMutation;


//#region 📖️SemioGrammar
/// 📖️ Normative handcrafted text grammar for this facet (`dialect grammar`).
pub const COMPONENT_GRAMMAR_SEMIO: &str = include_str!("📖️.grammar.semio");
pub const COMPONENT_GRAMMAR_PATH: &str = concat!(module_path!(), "::📖️.grammar.semio");
//#endregion 📖️SemioGrammar

//#region 🔖️HandcraftedOpCodecs
impl protocol::OpText for Puzzle2dMutation {
    fn parse_op(line: &str) -> Result<Self, semio_framework_diagnostic::TextError> {
        let variants = <Self as semio_framework_dsl_record::DslVariants>::variants();
        for (keyword, spec_fn) in &variants {
            let probe = format!("{} ", keyword);
            if line == keyword.as_str() || line.starts_with(&probe) {
                let record = semio_framework_dsl_record::parse(line, &(spec_fn.ordinary)(), &semio_framework_dsl_record::ParseOptions { limits: semio_framework_diagnostic::Limits::default(), mode: semio_framework_dsl_record::SourceMode::Inline })?;
                return <Self as semio_framework_dsl_record::DslVariants>::from_named_record(keyword, &record);
            }
        }
        Err(semio_framework_diagnostic::TextError::new(semio_framework_value::ValueRefusalKind::InvalidValue,(format!("unknown mutation line '{line}'")).to_string(),semio_framework_diagnostic::TextSpan::at(1,1)))
    }
    fn print_op(&self) -> String {
        let (keyword, record) = <Self as semio_framework_dsl_record::DslVariants>::to_named_record(self);
        let variants = <Self as semio_framework_dsl_record::DslVariants>::variants();
        let spec_fn = variants.iter().find(|(k, _)| k == &keyword).map(|(_, s)| *s).expect("variant spec must exist for its own keyword");
        semio_framework_dsl_record::print(&record, &(spec_fn.ordinary)(), semio_framework_dsl_record::JoinMode::Inline)
    }
}


//#endregion 🔖️HandcraftedOpCodecs



#[allow(unused_imports)]
mod mutations_wire_codec {
use crate::standards::v1::subsets::any::schema::mutations::Puzzle2dMutation;
use crate::Puzzle2dSnapshot;
use protocol::Mutation;
use serde_json::Value;

/// 🪚️ `mutation` with every numeric input rounded to the `precision` its input schema declares for it
/// (`x-semio-ui.precision`, decimal places) — what a gesture commits, so the row label, the history editor's value and
/// its stepper state one number on every host (a host that measures a drag in `f32` records 59.99996 for 60). An input
/// that declares no precision keeps its value.
pub fn puzzle2d_declared_precision(mutation: Puzzle2dMutation) -> Puzzle2dMutation {
    let Some(schema) = Mutation::<Puzzle2dSnapshot>::input_schema(&mutation).and_then(|schema| serde_json::from_str::<Value>(schema).ok()) else {
        return mutation;
    };
    let mut payload = Value::from(Mutation::<Puzzle2dSnapshot>::payload_value(&mutation));
    let mut rounded = false;
    for (name, declared) in schema.get("properties").and_then(Value::as_object).into_iter().flatten() {
        let Some(precision) = declared.get("x-semio-ui").and_then(|ui| ui.get("precision")).and_then(Value::as_u64) else { continue };
        let Some(value) = payload.get(name.as_str()).and_then(Value::as_f64) else { continue };
        let scale = 10f64.powi(precision.min(15) as i32);
        let quantized = (value * scale).round() / scale;
        if quantized != value || (quantized == 0.0 && value.is_sign_negative()) {
            payload[name.as_str()] = Value::from(if quantized == 0.0 { 0.0 } else { quantized });
            rounded = true;
        }
    }
    if !rounded {
        return mutation;
    }
    Mutation::<Puzzle2dSnapshot>::with_payload_value(&mutation, semio_framework_value::DslValue::from(&payload)).unwrap_or(mutation)
}
}
pub use mutations_wire_codec::*;
