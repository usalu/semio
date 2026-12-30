//! 🔧️ ChangeFormSetting is the ABSOLUTE set of ONE form-level field: the description, the welcome or thanks page, or one setting.
use crate::{FormsDiff, FormsSnapshot};
use crate::schema::definition::{FormsDefinition, FormsResultRange, FormsThanks, FormsTheme, FormsWelcome};
use protocol::{MutationKind, SemanticDescriptor};

/// 🔣️ One form-level field and its typed value (`None` clears it) — on the wire `{setting, value}`.
#[derive(Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(tag = "setting", content = "value", rename_all = "camelCase")]
pub enum FormSetting {
    Description(Option<String>),
    Welcome(Option<FormsWelcome>),
    Thanks(Option<FormsThanks>),
    SubmitLabel(Option<String>),
    ShowProgress(Option<bool>),
    Review(Option<bool>),
    Closed(Option<bool>),
    ResponseLimit(Option<u32>),
    ShowAnswers(Option<bool>),
    OpensAt(Option<String>),
    ClosesAt(Option<String>),
    ShuffleQuestions(Option<bool>),
    ShuffleOptions(Option<bool>),
    Results(Option<Vec<FormsResultRange>>),
    Theme(Option<FormsTheme>),
}

impl FormSetting {
    /// 🏷️ The field's label in English and German, as a history row names it.
    pub fn labels(&self) -> (&'static str, &'static str) {
        match self {
            Self::Description(_) => ("description", "Beschreibung"),
            Self::Welcome(_) => ("welcome page", "Willkommensseite"),
            Self::Thanks(_) => ("thank-you page", "Dankesseite"),
            Self::SubmitLabel(_) => ("submit label", "Absende-Beschriftung"),
            Self::ShowProgress(_) => ("progress display", "Fortschrittsanzeige"),
            Self::Review(_) => ("review page", "Prüfseite"),
            Self::Closed(_) => ("closed flag", "Geschlossen-Kennzeichen"),
            Self::ResponseLimit(_) => ("response limit", "Antwortlimit"),
            Self::ShowAnswers(_) => ("answer display", "Antwortanzeige"),
            Self::OpensAt(_) => ("opening time", "Öffnungszeit"),
            Self::ClosesAt(_) => ("closing time", "Schließzeit"),
            Self::ShuffleQuestions(_) => ("question order", "Fragenreihenfolge"),
            Self::ShuffleOptions(_) => ("choice order", "Auswahlreihenfolge"),
            Self::Results(_) => ("result texts", "Ergebnistexte"),
            Self::Theme(_) => ("appearance", "Erscheinungsbild"),
        }
    }

    /// 🏷️ The wire name of the field this value sets.
    pub fn name(&self) -> &'static str {
        match self {
            Self::Description(_) => "description",
            Self::Welcome(_) => "welcome",
            Self::Thanks(_) => "thanks",
            Self::SubmitLabel(_) => "submitLabel",
            Self::ShowProgress(_) => "showProgress",
            Self::Review(_) => "review",
            Self::Closed(_) => "closed",
            Self::ResponseLimit(_) => "responseLimit",
            Self::ShowAnswers(_) => "showAnswers",
            Self::OpensAt(_) => "opensAt",
            Self::ClosesAt(_) => "closesAt",
            Self::ShuffleQuestions(_) => "shuffleQuestions",
            Self::ShuffleOptions(_) => "shuffleOptions",
            Self::Results(_) => "results",
            Self::Theme(_) => "theme",
        }
    }

    /// 🔎️ The same field as `definition` holds it now — what an undo restores.
    pub fn read(&self, definition: &FormsDefinition) -> Self {
        let settings = definition.settings.as_ref();
        match self {
            Self::Description(_) => Self::Description(definition.description.clone()),
            Self::Welcome(_) => Self::Welcome(definition.welcome.clone()),
            Self::Thanks(_) => Self::Thanks(definition.thanks.clone()),
            Self::SubmitLabel(_) => Self::SubmitLabel(settings.and_then(|settings| settings.submit_label.clone())),
            Self::ShowProgress(_) => Self::ShowProgress(settings.and_then(|settings| settings.show_progress)),
            Self::Review(_) => Self::Review(settings.and_then(|settings| settings.review)),
            Self::Closed(_) => Self::Closed(settings.and_then(|settings| settings.closed)),
            Self::ResponseLimit(_) => Self::ResponseLimit(settings.and_then(|settings| settings.response_limit)),
            Self::ShowAnswers(_) => Self::ShowAnswers(settings.and_then(|settings| settings.show_answers)),
            Self::OpensAt(_) => Self::OpensAt(settings.and_then(|settings| settings.opens_at.clone())),
            Self::ClosesAt(_) => Self::ClosesAt(settings.and_then(|settings| settings.closes_at.clone())),
            Self::ShuffleQuestions(_) => Self::ShuffleQuestions(settings.and_then(|settings| settings.shuffle_questions)),
            Self::ShuffleOptions(_) => Self::ShuffleOptions(settings.and_then(|settings| settings.shuffle_options)),
            Self::Results(_) => Self::Results(definition.results.clone()),
            Self::Theme(_) => Self::Theme(definition.theme.clone()),
        }
    }

    /// ✏️ Sets this field on `definition`; settings that hold nothing are absent.
    pub fn set_on(&self, definition: &mut FormsDefinition) {
        let mut settings = definition.settings.take().unwrap_or_default();
        match self.clone() {
            Self::Description(value) => definition.description = value,
            Self::Welcome(value) => definition.welcome = value,
            Self::Thanks(value) => definition.thanks = value,
            Self::SubmitLabel(value) => settings.submit_label = value,
            Self::ShowProgress(value) => settings.show_progress = value,
            Self::Review(value) => settings.review = value,
            Self::Closed(value) => settings.closed = value,
            Self::ResponseLimit(value) => settings.response_limit = value,
            Self::ShowAnswers(value) => settings.show_answers = value,
            Self::OpensAt(value) => settings.opens_at = value,
            Self::ClosesAt(value) => settings.closes_at = value,
            Self::ShuffleQuestions(value) => settings.shuffle_questions = value,
            Self::ShuffleOptions(value) => settings.shuffle_options = value,
            Self::Results(value) => definition.results = value,
            Self::Theme(value) => definition.theme = value,
        }
        definition.settings = (settings != Default::default()).then_some(settings);
    }
}

/// 🎚️ Sets `change`'s form-level field to `change`'s value.
#[derive(Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, dsl::MutationLeaf, semio_framework_value::RetireOwned)]
#[mutation_leaf(contract = ::protocol)]
#[value(rename_all = "camelCase")]
pub struct ChangeFormSetting {
    #[value(flatten)]
    pub change: FormSetting,
    /// 🔒️ The value an undo expects to still hold; a different one refuses the event instead of overwriting it.
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub expected: Option<FormSetting>,
}

/// 🌲️ Canonical tree of the flattened wire `{setting, value}`.
impl semio_framework_pack_json::ArtifactCanonicalJsonTree for ChangeFormSetting {
    fn canonical_tree_node(&self) -> Result<semio_framework_pack_json::ArtifactCanonicalJsonNode<'_>, semio_framework_value::ValueError> {
        match semio_framework_pack_json::ArtifactCanonicalJsonTree::canonical_tree_node(&self.change)? {
            semio_framework_pack_json::ArtifactCanonicalJsonNode::Object(count) => Ok(semio_framework_pack_json::ArtifactCanonicalJsonNode::Object(count + usize::from(self.expected.is_some()))),
            _ => Err(semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated, "Forms setting must project a JSON object")),
        }
    }
    fn canonical_tree_child(&self, ordinal: usize) -> Result<&dyn semio_framework_pack_json::ArtifactCanonicalJsonTree, semio_framework_value::ValueError> {
        match self.expected.as_ref().filter(|_| ordinal == 2) {
            Some(expected) => Ok(expected),
            None => semio_framework_pack_json::ArtifactCanonicalJsonTree::canonical_tree_child(&self.change, ordinal),
        }
    }
    fn canonical_tree_key(&self, ordinal: usize) -> Result<semio_framework_pack_json::ArtifactCanonicalJsonText<'_>, semio_framework_value::ValueError> {
        if ordinal == 2 && self.expected.is_some() { return Ok("expected".into()); }
        semio_framework_pack_json::ArtifactCanonicalJsonTree::canonical_tree_key(&self.change, ordinal)
    }
}

impl<Op> MutationKind<FormsSnapshot, Op> for ChangeFormSetting
where
    Op: protocol::Mutation<FormsSnapshot, Diff = FormsDiff> + From<ChangeFormSetting>,
{
    const SEMANTICS: SemanticDescriptor = SemanticDescriptor { verb: "change", entity: "form-setting", kind: "change-form-setting", record: "ChangedFormSetting" };

    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        let (en, de) = self.change.labels();
        semio_ui_locale::LocalizedLabel::native(&format!("Change form {en}"), &format!("{de} des Formulars ändern"))
    }
    fn target(&self) -> Vec<String> {
        vec![self.change.name().to_string()]
    }
}

impl<Op> protocol::ColdMutationKind<FormsSnapshot, Op> for ChangeFormSetting
where
    Op: protocol::ColdMutation<FormsSnapshot, ReferenceDiff = FormsDiff> + From<ChangeFormSetting>,
{
    fn diff(&self, base: &FormsSnapshot) -> protocol::MutationOutcome<FormsDiff> {
        crate::standards::v1::subsets::any::schema::mutations::component::change_form_setting::diff::diff(self, base)
    }
    fn inverse(&self, base: &FormsSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
        crate::standards::v1::subsets::any::schema::mutations::component::change_form_setting::inverse::inverse(self, base)
    }
}
