//! ⏳️ Sets or clears the grace period, in milliseconds, before an operation's progress group is revealed.
use super::super::super::{SettingEdit, UiPreferences, UiPreferencesDiff};
use super::super::UiPreferencesConfigMutation;
use semio_framework_value_derive::{FromValue, ToValue};
use std::sync::LazyLock;

/// ⏳️ The default, range and step the `operationRevealDelay` schema property declares, in milliseconds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OperationRevealDelayBounds {
    pub default: u32,
    pub minimum: u32,
    pub maximum: u32,
    pub step: u32,
}

static BOUNDS: LazyLock<OperationRevealDelayBounds> = LazyLock::new(|| {
    let schema: serde_json::Value = serde_json::from_str(include_str!("../../🎨️ui-preferences/🔣️.json")).expect("authored UI preference schema");
    let property = &schema["properties"]["operationRevealDelay"];
    let integer = &property["anyOf"][0];
    let bound = |value: &serde_json::Value| u32::try_from(value.as_u64().expect("authored operation reveal delay bound")).expect("bound fits u32");
    OperationRevealDelayBounds { default: bound(&property["default"]), minimum: bound(&integer["minimum"]), maximum: bound(&integer["maximum"]), step: bound(&integer["multipleOf"]) }
});

static COPY: LazyLock<[[String; 2]; 2]> = LazyLock::new(|| {
    let schema: serde_json::Value = serde_json::from_str(include_str!("🧬️schema/🔣️.json")).expect("authored operation reveal delay mutation schema");
    let ui = &schema["properties"]["operationRevealDelay"]["x-semio-ui"];
    let text = |field: &str, locale: &str| ui[field][locale].as_str().expect("authored operation reveal delay copy").to_owned();
    [[text("label", "en"), text("label", "de")], [text("description", "en"), text("description", "de")]]
});

/// ⏳️ The settings label of the operation reveal delay, the schema's own `x-semio-ui.label` in English or German.
pub fn operation_reveal_delay_label(german: bool) -> &'static str {
    COPY[0][usize::from(german)].as_str()
}

/// ⏳️ The settings description of the operation reveal delay, the schema's own `x-semio-ui.description` in English or German.
pub fn operation_reveal_delay_description(german: bool) -> &'static str {
    COPY[1][usize::from(german)].as_str()
}

/// ⏳️ The bounds of the operation reveal delay, read once from the schema (`🎨️ui-preferences/🔣️.json`) the settings row and the validator share.
pub fn operation_reveal_delay_bounds() -> OperationRevealDelayBounds {
    *BOUNDS
}

/// ⏳️ The delay a shell applies: the stored preference, else the schema default, snapped to the declared step and held inside the declared range (twin of `resolveOperationRevealDelayV1`).
pub fn resolve_operation_reveal_delay(stored: Option<u32>) -> u32 {
    let bounds = operation_reveal_delay_bounds();
    let Some(stored) = stored else { return bounds.default };
    let snapped = (stored + bounds.step / 2) / bounds.step * bounds.step;
    snapped.clamp(bounds.minimum, bounds.maximum)
}

#[derive(Clone, Debug, PartialEq, ToValue, FromValue, dsl::MutationLeaf)]
#[mutation_leaf(contract = ::protocol)]
#[value(rename_all = "camelCase")]
pub struct SetOperationRevealDelay {
    pub operation_reveal_delay: Option<u32>,
}
pub fn set_operation_reveal_delay(operation_reveal_delay: Option<u32>) -> UiPreferencesConfigMutation {
    UiPreferencesConfigMutation::SetOperationRevealDelay(SetOperationRevealDelay { operation_reveal_delay })
}
impl protocol::MutationKind<UiPreferences, UiPreferencesConfigMutation> for SetOperationRevealDelay {
    const SEMANTICS: protocol::SemanticDescriptor = protocol::SemanticDescriptor { verb: "set", entity: "operation-reveal-delay", kind: "set-operation-reveal-delay", record: "Set" };

    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        semio_ui_locale::LocalizedLabel::native(&format!("Set operation reveal delay to {:?}", self.operation_reveal_delay), &format!("Einblendeverzögerung für Vorgänge auf {:?} setzen", self.operation_reveal_delay))
    }

    fn target(&self) -> Vec<String> {
        vec!["operation-reveal-delay".to_string()]
    }
}

impl protocol::ColdMutationKind<UiPreferences, UiPreferencesConfigMutation> for SetOperationRevealDelay {
    fn diff(&self, base: &UiPreferences) -> protocol::MutationOutcome<UiPreferencesDiff> {
        let OperationRevealDelayBounds { minimum, maximum, step, .. } = *BOUNDS;
        if let Some(delay) = self.operation_reveal_delay {
            if delay < minimum || delay > maximum || delay % step != 0 {
                return protocol::MutationOutcome::new(UiPreferencesDiff::default()).absorb_messages([protocol::MutationMessage::error("mutation.out-of-range", format!("operation reveal delay must be a multiple of {step} between {minimum} and {maximum} milliseconds.")).at(["operation-reveal-delay"])]);
            }
        }
        if base.operation_reveal_delay == self.operation_reveal_delay {
            return protocol::MutationOutcome::new(UiPreferencesDiff::default()).warning("mutation.no-op", "operation reveal delay is already selected.");
        }
        protocol::MutationOutcome::new(UiPreferencesDiff { operation_reveal_delay: Some(SettingEdit::new(self.operation_reveal_delay)), ..UiPreferencesDiff::default() })
    }
    fn inverse(&self, base: &UiPreferences) -> Result<Vec<UiPreferencesConfigMutation>, semio_framework_value::ValueError> {
        Ok(vec![UiPreferencesConfigMutation::SetOperationRevealDelay(Self { operation_reveal_delay: base.operation_reveal_delay })])
    }
}
