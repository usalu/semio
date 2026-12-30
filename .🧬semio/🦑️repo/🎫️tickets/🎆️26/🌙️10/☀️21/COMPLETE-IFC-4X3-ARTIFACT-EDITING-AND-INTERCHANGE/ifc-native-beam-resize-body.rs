//! 📏️ Prepared beam dimensions for the ordinary editor's retained staged body.
use semio_plugin::action_staging::{StagedFormLayout, StagedFormStatus, StagedFormToken};
use semio_plugin_decl_staged_form::{
    StagedBindingEditView, StagedBodyBinding, StagedBodyControl, StagedBodySource,
    StagedFormBindingSource, StagedScalarControl, StagedScalarKind,
};
use semio_framework_value::{DslValue, Number, ValueError, ValueRefusalKind};
use semio_ui_locale::Locale;

const CONTROLLER: &str = "s.stdio.ifc@4x3/*#editor";
const PATHS: [[&str; 1]; 3] = [["length"], ["width"], ["height"]];
const EN: [&str; 3] = ["Beam length (model units)", "Section width (model units)", "Section height (model units)"];
const DE: [&str; 3] = ["Trägerlänge (Modelleinheiten)", "Querschnittsbreite (Modelleinheiten)", "Querschnittshöhe (Modelleinheiten)"];

#[derive(semio_framework_value::RetireOwned)]
pub(super) struct BeamDimensionInput {
    pub(super) token: StagedFormToken,
    pub(super) field: usize,
    pub(super) text: String,
    pub(super) valid: bool,
}

impl StagedFormBindingSource for BeamDimensionInput {
    fn token(&self) -> &StagedFormToken { &self.token }
    fn layout(&self) -> StagedFormLayout { StagedFormLayout::Preserve }
    fn edits(&self) -> usize { 1 }
    fn edit(&self, index: usize) -> Result<StagedBindingEditView<'_>, ValueError> {
        if index != 0 { return Err(invalid()); }
        Ok(StagedBindingEditView::Text { path: PATHS.get(self.field).ok_or_else(invalid)? })
    }
}

/// 🔤️ Parses one bounded draft control before preparing a numeric commit argument.
pub(super) fn dimension_value(text: &str, locale: Locale) -> Option<f64> {
    if text.is_empty() || text.len() > 64 { return None; }
    let text = text.trim();
    let mut buffer = [0; 64];
    let input = if locale == Locale::De && text.contains(',') {
        if text.contains('.') || text.bytes().filter(|byte| *byte == b',').count() != 1 { return None; }
        for (index, byte) in text.bytes().enumerate() {
            buffer[index] = if byte == b',' { b'.' } else { byte };
        }
        std::str::from_utf8(&buffer[..text.len()]).ok()?
    } else {
        text
    };
    if input.ends_with('.') || input.contains(".e") || input.contains(".E") { return None; }
    let value = input.parse::<f64>().ok()?;
    (value.is_finite() && value > 0.0).then_some(value)
}

/// 🧮️ Reads current or edited dimensions while preserving a user's partial input.
pub(super) fn draft_values(
    fields: &[(&DslValue, f64); 3],
    locale: Locale,
) -> Result<[Option<f64>; 3], ValueError> {
    let mut interpreted = [None; 3];
    for (index, (field, current)) in fields.iter().enumerate() {
        interpreted[index] = match field {
            DslValue::Null if current.is_finite() && *current > 0.0 => Some(*current),
            DslValue::String(text) if text.len() <= 64 => dimension_value(text, locale),
            DslValue::Number(number) => {
                let value = number.as_f64();
                (value.is_finite() && value > 0.0).then_some(value)
            }
            _ => return Err(invalid()),
        };
    }
    Ok(interpreted)
}

/// ♻️ Returns canonical numeric dimensions only when the native shape would change.
pub(super) fn changed_values(
    interpreted: [Option<f64>; 3],
    current: [f64; 3],
) -> Option<[DslValue; 3]> {
    let [Some(length), Some(width), Some(height)] = interpreted else { return None };
    let next = [length, width, height];
    (next != current).then(|| next.map(|value| DslValue::Number(Number::Float(value))))
}

#[derive(semio_framework_value::RetireOwned)]
pub(super) struct BeamResizeBodySource {
    pub(super) status: StagedFormStatus,
    pub(super) locale: Locale,
    pub(super) inputs: Vec<BeamDimensionInput>,
    pub(super) geometry_error: bool,
}

impl StagedBodySource for BeamResizeBodySource {
    fn identity(&self) -> usize { self as *const _ as usize }
    fn title(&self) -> &str {
        match self.locale { Locale::En => "Resize rectangular beam", Locale::De => "Rechteckigen Träger dimensionieren" }
    }
    fn status(&self) -> &StagedFormStatus { &self.status }
    fn controls(&self) -> usize { PATHS.len() }

    fn control(&self, index: usize) -> Result<StagedBodyControl<'_>, ValueError> {
        let input = self.inputs.get(index).ok_or_else(invalid)?;
        if self.inputs.len() != PATHS.len() || input.field != index ||
           input.token != self.status.token || input.text.len() > 64 {
            return Err(invalid());
        }
        let labels = match self.locale { Locale::En => &EN, Locale::De => &DE };
        let error = (!input.valid).then_some(match self.locale {
            Locale::En => "Enter a finite positive dimension.",
            Locale::De => "Eine endliche positive Abmessung eingeben.",
        }).or_else(|| (self.geometry_error && index == 0).then_some(match self.locale { Locale::En => "These dimensions cannot be safely represented for this beam.", Locale::De => "Diese Abmessungen können für diesen Träger nicht sicher dargestellt werden." }));
        Ok(StagedBodyControl {
            scalar: StagedScalarControl {
                owner: self.identity(), address: index as u64, controller: CONTROLLER,
                label: labels.get(index).copied().ok_or_else(invalid)?, description: None, disabled: false,
                kind: StagedScalarKind::Text { value: &input.text },
            },
            required: true,
            error,
            binding: Some(StagedBodyBinding::Source(input)),
        })
    }
}

fn invalid() -> ValueError {
    ValueError::literal(ValueRefusalKind::InvalidValue, "beam.resize-staged-body")
}

#[cfg(test)]
mod tests {
    use super::*;
    use semio_plugin_decl_staged_form::{staged_body_composition, validate_staged_binding_source};

    #[test]
    fn bounded_decimal_drafts_match_the_neutral_vector() {
        let cases: serde_json::Value = serde_json::from_str(include_str!("ifc-native-beam-resize-draft-cases.json")).unwrap();
        for row in cases["cases"].as_array().unwrap() {
            let locale = match row["locale"].as_str().unwrap() { "en" => Locale::En, "de" => Locale::De, value => panic!("{value}") };
            let input = row["input"].as_str().unwrap();
            assert_eq!(dimension_value(input, locale), row["value"].as_f64(), "{locale:?}: {input}");
        }
    }

    #[test]
    fn published_dimensions_seed_null_fields_and_only_changes_are_ready() {
        let cases: serde_json::Value = serde_json::from_str(include_str!("ifc-native-beam-resize-stage-cases.json")).unwrap();
        let baseline = std::array::from_fn(|index| cases["baseline"][index].as_f64().unwrap());
        for row in cases["cases"].as_array().unwrap() {
            let locale = match row["locale"].as_str().unwrap() { "en" => Locale::En, "de" => Locale::De, value => panic!("{value}") };
            let fields: [DslValue; 3] = std::array::from_fn(|index| semio_framework_pack_json::to_dsl_value(&row["fields"][index]));
            let references = std::array::from_fn(|index| (&fields[index], baseline[index]));
            let values = draft_values(&references, locale).unwrap();
            let expected = std::array::from_fn(|index| row["values"][index].as_f64());
            assert_eq!(values, expected, "{}", row["id"]);
            assert_eq!(changed_values(values, baseline).is_some(), row["ready"].as_bool().unwrap(), "{}", row["id"]);
        }
    }

    #[test]
    fn each_dimension_has_one_independent_retained_text_binding() {
        let token = StagedFormToken {
            action: "resizeRectangularBeam".into(), generation: "1".into(),
            revision: "aa".repeat(32), window: "ifc-inspector-1".into(),
        };
        let inputs = ["5", "0,5", "0,8"].into_iter().enumerate().map(|(field, text)| BeamDimensionInput {
            token: token.clone(), field, text: text.into(), valid: true,
        }).collect();
        let status = StagedFormStatus {
            token, ready: false, commit_args: None, diagnostics: Vec::new(), diagnostic_offset: "0".into(), diagnostic_total: "0".into(),
        };
        let mut source = BeamResizeBodySource { status, locale: Locale::De, inputs, geometry_error: false };
        assert_eq!(source.controls(), 3);
        staged_body_composition(&source).unwrap();
        for (index, expected) in PATHS.iter().enumerate() {
            let input = &source.inputs[index];
            let control = source.control(index).unwrap();
            assert_eq!(control.scalar.label, DE[index]);
            assert!(matches!(control.scalar.kind, StagedScalarKind::Text { .. }));
            validate_staged_binding_source(input).unwrap();
            let StagedBindingEditView::Text { path } = input.edit(0).unwrap() else { panic!("text binding expected") };
            assert_eq!(path.segment(0), Some(expected[0]));
        }
        source.geometry_error = true;
        assert_eq!(source.control(0).unwrap().error, Some("Diese Abmessungen können für diesen Träger nicht sicher dargestellt werden."));
        assert!(matches!(source.control(0).unwrap().scalar.kind, StagedScalarKind::Text { value: "5" }));
        assert!(!source.status.ready && source.status.commit_args.is_none());
    }
}
