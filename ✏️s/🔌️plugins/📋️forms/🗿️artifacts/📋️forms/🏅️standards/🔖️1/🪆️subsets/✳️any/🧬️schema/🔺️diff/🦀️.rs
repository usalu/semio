//! 🧬️ Forms diff schema — sparse positional edits over the artifact.

use crate::schema::mutations::change_block_field::mutation::BlockField;
use crate::schema::response::FormsResponse;
use crate::schema::definition::{FormsSettings, FormsThanks, FormsTheme, FormsWelcome};
use crate::{FormExpr, FormQuestion, FormStep, FormsSnapshot};
use framework_schema::ArtifactSchema;
use protocol::MutationDiff;

//#region 🔖️Diff
/// 🔺️ Sparse durable domain edits and their derived child projections: scalar slots, positional step and response row deltas
/// (steps carry nested positional question deltas). The derived `structure` and `results` child handles are never carried: `apply`
/// re-derives them from the steps and responses it leaves behind.
#[derive(Clone, Debug, Default, PartialEq, semio_framework_value::ToValue, ArtifactSchema)]
#[value(rename_all = "camelCase", default)]
#[artifact_schema(id = "s.forms.forms")]
pub struct FormsDiff {
    #[state(artifact)]
    #[value(skip_serializing_if = "Option::is_none")]
    pub schema: Option<String>,
    #[state(artifact)]
    #[value(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    #[state(artifact)]
    #[value(skip_serializing_if = "Option::is_none")]
    pub version: Option<String>,
    #[state(artifact)]
    #[value(skip_serializing_if = "Option::is_none")]
    pub title: Option<FormsOptionalText>,
    #[state(artifact)]
    #[value(skip_serializing_if = "Option::is_none")]
    pub steps: Option<FormsStepsDelta>,
    #[state(artifact)]
    #[value(skip_serializing_if = "Option::is_none")]
    pub responses: Option<FormsResponsesDelta>,
    #[state(artifact)]
    #[value(skip_serializing_if = "Option::is_none")]
    pub description: Option<FormsOptionalText>,
    #[state(artifact)]
    #[value(skip_serializing_if = "Option::is_none")]
    pub welcome: Option<FormsOptionalWelcome>,
    #[state(artifact)]
    #[value(skip_serializing_if = "Option::is_none")]
    pub thanks: Option<FormsOptionalThanks>,
    #[state(artifact)]
    #[value(skip_serializing_if = "Option::is_none")]
    pub settings: Option<FormsOptionalSettings>,
    #[state(artifact)]
    #[value(skip_serializing_if = "Option::is_none")]
    pub results: Option<FormsOptionalResults>,
    #[state(artifact)]
    #[value(skip_serializing_if = "Option::is_none")]
    pub theme: Option<FormsOptionalTheme>,
}

impl semio_framework_value::FromValue for FormsDiff {
    fn from_value(value: semio_framework_value::DslValue) -> Result<Self, semio_framework_value::ValueError> {
        let mut result = Self::default();
        let mut seen = 0u16;
        for (key, value) in semio_framework_value::DslValue::into_object(value)? {
            let bit = match key.as_str() {
                "schema" => 1,
                "id" => 2,
                "version" => 4,
                "title" => 8,
                "steps" => 16,
                "responses" => 32,
                "description" => 64,
                "welcome" => 128,
                "thanks" => 256,
                "settings" => 512,
                "results" => 1024,
                "theme" => 2048,
                _ => return Err(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, format!("unknown Forms diff field {key}"))),
            };
            if seen & bit != 0 {
                return Err(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, format!("duplicate Forms diff field {key}")));
            }
            seen |= bit;
            match key.as_str() {
                "schema" => result.schema = Some(semio_framework_value::FromValue::from_value(value)?),
                "id" => result.id = Some(semio_framework_value::FromValue::from_value(value)?),
                "version" => result.version = Some(semio_framework_value::FromValue::from_value(value)?),
                "title" => result.title = Some(semio_framework_value::FromValue::from_value(value)?),
                "steps" => result.steps = Some(semio_framework_value::FromValue::from_value(value)?),
                "responses" => result.responses = Some(semio_framework_value::FromValue::from_value(value)?),
                "description" => result.description = Some(semio_framework_value::FromValue::from_value(value)?),
                "welcome" => result.welcome = Some(semio_framework_value::FromValue::from_value(value)?),
                "thanks" => result.thanks = Some(semio_framework_value::FromValue::from_value(value)?),
                "settings" => result.settings = Some(semio_framework_value::FromValue::from_value(value)?),
                "results" => result.results = Some(semio_framework_value::FromValue::from_value(value)?),
                "theme" => result.theme = Some(semio_framework_value::FromValue::from_value(value)?),
                _ => unreachable!(),
            }
        }
        result.validate().map_err(|message| semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, message))?;
        Ok(result)
    }
}

impl FormsDiff {
    /// 🪆️ Enforces the document marker.
    pub fn validate(&self) -> Result<(), String> {
        if self.schema.as_deref().is_some_and(|value| value != "forms.form") { return Err("invalid Forms document marker".into()); }
        Ok(())
    }
}
//#endregion 🔖️Diff

//#region 🔖️DeltaHelpers
/// 🧱️ Carries an optional text as a present slot, so clearing it stays distinct from leaving it untouched on every wire.
#[derive(Clone, Debug, Default, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase", default, deny_unknown_fields)]
pub struct FormsOptionalText {
    pub value: Option<String>,
}

/// 🫥️ A present condition slot.
#[derive(Clone, Debug, Default, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase", default, deny_unknown_fields)]
pub struct FormsOptionalExpr {
    pub value: Option<FormExpr>,
}

/// 👋️ A present welcome slot.
#[derive(Clone, Debug, Default, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_value::RetireOwned)]
#[value(rename_all = "camelCase", default, deny_unknown_fields)]
pub struct FormsOptionalWelcome {
    pub value: Option<FormsWelcome>,
}

/// 🙏️ A present thanks slot.
#[derive(Clone, Debug, Default, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_value::RetireOwned)]
#[value(rename_all = "camelCase", default, deny_unknown_fields)]
pub struct FormsOptionalThanks {
    pub value: Option<FormsThanks>,
}

/// 🎨️ A present theme slot.
#[derive(Clone, Debug, Default, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_value::RetireOwned)]
#[value(rename_all = "camelCase", default, deny_unknown_fields)]
pub struct FormsOptionalTheme {
    pub value: Option<FormsTheme>,
}

/// ⚙️ A present settings slot.
#[derive(Clone, Debug, Default, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_value::RetireOwned)]
#[value(rename_all = "camelCase", default, deny_unknown_fields)]
pub struct FormsOptionalSettings {
    pub value: Option<FormsSettings>,
}

/// 🩹 Field patch of one question: the kind when it changes plus the typed field settings, at most one per field.
#[derive(Clone, Debug, Default, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_value::RetireOwned)]
#[value(rename_all = "camelCase", default)]
pub struct FormsQuestionPatch {
    pub kind: Option<String>,
    pub changes: Vec<BlockField>,
}

/// 🩹 Field patch of one step: title, description and the nested positional question delta.
#[derive(Clone, Debug, Default, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_value::RetireOwned)]
#[value(rename_all = "camelCase", default)]
pub struct FormsStepPatch {
    pub title: Option<String>,
    pub description: Option<FormsOptionalText>,
    pub condition: Option<FormsOptionalExpr>,
    pub blocks: Option<FormsQuestionsDelta>,
}


/// 🔑️ Keys the foreign playbook question rows by their id.
pub(crate) struct FormsQuestionKeys;

impl protocol::list_delta::KeyOf<FormQuestion> for FormsQuestionKeys {
    type Key = String;
    fn key_of(row: &FormQuestion) -> String { row.id.clone() }
}

/// 🔑️ Keys the foreign playbook step rows by their id.
pub(crate) struct FormsStepKeys;

impl protocol::list_delta::KeyOf<FormStep> for FormsStepKeys {
    type Key = String;
    fn key_of(row: &FormStep) -> String { row.id.clone() }
}

protocol::list_delta! {
    /// 🧩 Positional row delta of the questions of one step.
    pub FormsQuestionsDelta { removal: FormsQuestionRemoval, insertion: FormsQuestionInsertion, relocation: FormsQuestionRelocation, modification: FormsQuestionsModification, row: FormQuestion, patch: FormsQuestionPatch, list: Vec<FormQuestion>, key: String = by FormsQuestionKeys, values_only }
}

protocol::list_delta! {
    /// 🧩 Positional row delta of the steps.
    pub FormsStepsDelta { removal: FormsStepRemoval, insertion: FormsStepInsertion, relocation: FormsStepRelocation, modification: FormsStepsModification, row: FormStep, patch: FormsStepPatch, list: Vec<FormStep>, key: String = by FormsStepKeys, values_only }
}

protocol::plain_list_delta! {
    /// 🧩 Positional row delta of the immutable responses: a response is inserted or removed, never patched.
    pub FormsResponsesDelta { removal: FormsResponseRemoval, insertion: FormsResponseInsertion, relocation: FormsResponseRelocation, row: FormsResponse, list: Vec<FormsResponse>, key: String = by FormsResponsesKeys, values_only }
}

/// 🔑️ Keys the foreign `FormsResponse` rows of their list delta.
#[derive(Clone, Debug, PartialEq)]
pub struct FormsResponsesKeys;

impl protocol::list_delta::KeyOf<FormsResponse> for FormsResponsesKeys {
    type Key = String;
    fn key_of(row: &FormsResponse) -> String { row.id.clone() }
}


//#endregion 🔖️DeltaHelpers


impl protocol::list_delta::RowPatch<FormQuestion> for FormsQuestionPatch {
    fn commit_into(&self, row: &mut FormQuestion, _capability: protocol::ApplyCapability) -> Result<(), protocol::MutationApplyError> {
        if let Some(kind) = &self.kind {
            row.kind = kind.clone();
        }
        for change in &self.changes {
            change.set_on(row);
        }
        Ok(())
    }
    fn absorb(&mut self, later: Self) {
        for change in later.changes {
            match self.changes.iter_mut().find(|existing| std::mem::discriminant(*existing) == std::mem::discriminant(&change)) {
                Some(slot) => *slot = change,
                None => self.changes.push(change),
            }
        }
        self.kind = later.kind.or(self.kind.take());
    }
    fn inverse(&self, row: &FormQuestion) -> Self {
        Self { kind: self.kind.as_ref().map(|_| row.kind.clone()), changes: self.changes.iter().map(|change| change.read(row)).collect() }
    }
    fn is_empty(&self) -> bool {
        self.kind.is_none() && self.changes.is_empty()
    }
}

impl protocol::list_delta::RowPatch<FormStep> for FormsStepPatch {
    fn commit_into(&self, row: &mut FormStep, capability: protocol::ApplyCapability) -> Result<(), protocol::MutationApplyError> {
        if let Some(title) = &self.title {
            row.title = title.clone();
        }
        if let Some(description) = &self.description {
            row.description = description.value.clone();
        }
        if let Some(condition) = &self.condition {
            row.condition = condition.value.clone();
        }
        if let Some(delta) = &self.blocks {
            row.blocks = delta.commit_onto(&row.blocks, capability).map_err(|error| error.under(["blocks"]))?;
        }
        Ok(())
    }
    fn absorb(&mut self, later: Self) {
        self.title = later.title.or(self.title.take());
        self.description = later.description.or(self.description.take());
        self.condition = later.condition.or(self.condition.take());
        self.blocks = match (self.blocks.take(), later.blocks) {
            (Some(mut first), Some(later)) => {
                first.absorb(later);
                Some(first)
            }
            (first, later) => later.or(first),
        };
    }
    fn inverse(&self, row: &FormStep) -> Self {
        Self {
                        title: self.title.as_ref().map(|_| row.title.clone()),
            description: self.description.as_ref().map(|_| FormsOptionalText { value: row.description.clone() }),
            condition: self.condition.as_ref().map(|_| FormsOptionalExpr { value: row.condition.clone() }),
            blocks: self.blocks.as_ref().map(|delta| delta.inverse(&row.blocks)),
        }
    }
    fn is_empty(&self) -> bool {
        self.title.is_none() && self.description.is_none() && self.condition.is_none() && self.blocks.as_ref().is_none_or(FormsQuestionsDelta::is_empty)
    }
}



/// 🏆️ A present result-ranges slot.
#[derive(Clone, Debug, Default, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_value::RetireOwned)]
#[value(rename_all = "camelCase", default, deny_unknown_fields)]
pub struct FormsOptionalResults {
    pub value: Option<Vec<crate::schema::definition::FormsResultRange>>,
}

//#region 🔖️Apply
impl MutationDiff<FormsSnapshot> for FormsDiff {}

impl protocol::ColdMutationDiff<FormsSnapshot> for FormsDiff {
    fn absorb(&mut self, other: Self) {
        macro_rules! take {
            ($field:ident) => {
                if other.$field.is_some() {
                    self.$field = other.$field;
                }
            };
        }
        take!(schema);
        take!(id);
        take!(version);
        take!(title);
        take!(description);
        take!(welcome);
        take!(thanks);
        take!(settings);
        take!(results);
        take!(theme);
        self.steps = match (self.steps.take(), other.steps) {
            (Some(mut first), Some(later)) => {
                first.absorb(later);
                Some(first)
            }
            (first, later) => later.or(first),
        };
        self.responses = match (self.responses.take(), other.responses) {
            (Some(mut first), Some(later)) => {
                first.absorb(later);
                Some(first)
            }
            (first, later) => later.or(first),
        };
    }

    fn apply(&self, unpublished: &mut FormsSnapshot, capability: protocol::ApplyCapability) -> protocol::MutationApplyResult<()> {
        let invariant = |message: String| protocol::MutationApplyError { code: "mutation.apply.invariant".into(), message, target: Vec::new() };
        self.validate().map_err(|message| protocol::MutationApplyError { code: "mutation.apply.child-identity".into(), message, target: Vec::new() })?;
        let steps = match &self.steps {
            Some(delta) => Some(delta.commit_onto(&unpublished.definition.steps, capability).map_err(|error| error.under(["steps"]))?),
            None => None,
        };
        let structure = steps.as_ref().map(|steps| self.structure_after(unpublished, steps));
        let defined = steps.is_some() || self.description.is_some() || self.welcome.is_some() || self.thanks.is_some() || self.settings.is_some() || self.results.is_some() || self.theme.is_some();
        let definition = defined.then(|| {
            let base = &unpublished.definition;
            crate::schema::definition::FormsDefinition {
                steps: steps.unwrap_or_else(|| base.steps.clone()),
                description: self.description.as_ref().map_or_else(|| base.description.clone(), |slot| slot.value.clone()),
                welcome: self.welcome.as_ref().map_or_else(|| base.welcome.clone(), |slot| slot.value.clone()),
                thanks: self.thanks.as_ref().map_or_else(|| base.thanks.clone(), |slot| slot.value.clone()),
                settings: self.settings.as_ref().map_or_else(|| base.settings.clone(), |slot| slot.value.clone()),
                results: self.results.as_ref().map_or_else(|| base.results.clone(), |slot| slot.value.clone()),
                theme: self.theme.as_ref().map_or_else(|| base.theme.clone(), |slot| slot.value.clone()),
            }
        });
        if let (Some(definition), Some(delta)) = (&definition, &self.steps) {
            definition.validate_changed(|id| delta.inserted.iter().any(|entry| entry.row.id == id) || delta.modified.iter().any(|entry| entry.id == id)).map_err(invariant)?;
        }
        let responses = match &self.responses {
            Some(delta) => Some(delta.commit_onto(&unpublished.responses, capability).map_err(|error| error.under(["responses"]))?),
            None => None,
        };
        if let (Some(responses), Some(delta)) = (&responses, &self.responses) {
            for inserted in &delta.inserted {
                inserted.row.validate().map_err(invariant)?;
                if responses.iter().filter(|response| response.id == inserted.row.id).count() > 1 { return Err(invariant("duplicate response id".into())); }
            }
        }
        let results = responses.as_ref().map(|responses| self.results_after(unpublished, responses));
        if let Some(schema) = &self.schema { unpublished.schema = schema.clone(); }
        if let Some(id) = &self.id { unpublished.id = id.clone(); }
        if let Some(version) = &self.version { unpublished.version = version.clone(); }
        if let Some(title) = &self.title { unpublished.title = title.value.clone(); }
        if let Some(definition) = definition { unpublished.definition = definition; }
        if let Some(responses) = responses { unpublished.responses = responses; }
        if let Some(structure) = structure { unpublished.structure = structure; }
        if let Some(results) = results { unpublished.results = results; }
        Ok(())
    }
}

impl FormsDiff {
    /// 🪆️ The definition child identity after this diff, derived from the pages it touches.
    fn structure_after(&self, base: &FormsSnapshot, steps: &[FormStep]) -> crate::FormsStructureChild {
        let delta = self.steps.iter();
        let removed: Vec<&FormStep> = delta.clone().flat_map(|delta| delta.removed.iter().map(|entry| entry.id.as_str()).chain(delta.modified.iter().map(|entry| entry.id.as_str())))
            .filter_map(|id| base.definition.steps.iter().find(|step| step.id == id)).collect();
        let inserted: Vec<&FormStep> = delta.flat_map(|delta| delta.inserted.iter().map(|entry| entry.row.id.as_str()).chain(delta.modified.iter().map(|entry| entry.id.as_str())))
            .filter_map(|id| steps.iter().find(|step| step.id == id)).collect();
        crate::forms_structure_child_after(&base.structure, &removed, &inserted, steps).unwrap_or_else(|| crate::forms_structure_child(steps))
    }

    /// 📨️ The response child identity after this diff, derived from the responses it moves in or out.
    fn results_after(&self, base: &FormsSnapshot, responses: &[FormsResponse]) -> crate::FormsResultsChild {
        let delta = self.responses.iter();
        let removed: Vec<&FormsResponse> = delta.clone().flat_map(|delta| delta.removed.iter()).filter_map(|entry| base.responses.get(entry.index)).collect();
        let inserted: Vec<&FormsResponse> = delta.flat_map(|delta| delta.inserted.iter().map(|entry| &entry.row)).collect();
        crate::forms_results_child_after(&base.results, &removed, &inserted).unwrap_or_else(|| crate::forms_results_child(responses))
    }
}

impl protocol::DiffAlgebra<FormsSnapshot> for FormsDiff {
    fn is_empty(&self) -> bool {
        self.schema.is_none() && self.id.is_none() && self.version.is_none() && self.title.is_none() && self.steps.as_ref().is_none_or(FormsStepsDelta::is_empty) && self.responses.as_ref().is_none_or(FormsResponsesDelta::is_empty) && self.description.is_none() && self.welcome.is_none() && self.thanks.is_none() && self.settings.is_none() && self.results.is_none() && self.theme.is_none()
    }
}

impl protocol::ColdDiffAlgebra<FormsSnapshot> for FormsDiff {
    fn inverse(&self, base: &FormsSnapshot) -> Self {
        Self {
            schema: self.schema.as_ref().map(|_| base.schema.clone()),
            id: self.id.as_ref().map(|_| base.id.clone()),
            version: self.version.as_ref().map(|_| base.version.clone()),
            title: self.title.as_ref().map(|_| FormsOptionalText { value: base.title.clone() }),
            steps: self.steps.as_ref().map(|delta| delta.inverse(&base.definition.steps)),
            responses: self.responses.as_ref().map(|delta| delta.inverse(&base.responses)),
            description: self.description.as_ref().map(|_| FormsOptionalText { value: base.definition.description.clone() }),
            welcome: self.welcome.as_ref().map(|_| FormsOptionalWelcome { value: base.definition.welcome.clone() }),
            thanks: self.thanks.as_ref().map(|_| FormsOptionalThanks { value: base.definition.thanks.clone() }),
            settings: self.settings.as_ref().map(|_| FormsOptionalSettings { value: base.definition.settings.clone() }),
            results: self.results.as_ref().map(|_| FormsOptionalResults { value: base.definition.results.clone() }),
            theme: self.theme.as_ref().map(|_| FormsOptionalTheme { value: base.definition.theme.clone() }),
        }
    }
}
//#endregion 🔖️Apply

//#region 🧪️Tests
#[cfg(test)]
#[path = "../🧪️tests/🐘️scale/🦀️.rs"]
mod scale_tests;
//#endregion 🧪️Tests
