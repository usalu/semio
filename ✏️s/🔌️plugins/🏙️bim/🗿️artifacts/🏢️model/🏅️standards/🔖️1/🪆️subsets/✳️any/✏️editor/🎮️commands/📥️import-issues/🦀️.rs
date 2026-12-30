//! 📥️ `importIssues`: asks the host for a BCF file, which is read through the paged file route and taken over as one history row. The command only opens the file choice; the bytes reach
//! [`IssueStream`], never an argument or an event. Issues and comments the model already holds are skipped. BCF topics stand on their own, so an
//! issue whose components name no element of the model is taken over without those links, and the notice counts the missing elements.

use semio_s_artifact_bim_model_authored::standards::v1::subsets::any::io::bcf::{guid_of, Document};
use semio_s_artifact_bim_model_authored::standards::v1::subsets::any::io::bcf::{issues_of, resolver_of, BcfCursor};
use semio_s_artifact_bim_model_dispatch_context::editor::bim::dispatch_context::BimDispatchCtx;
use semio_s_artifact_bim_model_mut_any_190::standards::v1::subsets::any::schema::mutations::{leaves::create_issue_comment::CreateIssueComment, ModelMutation};
use semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::ModelSnapshot;
use semio_framework::kernel::UiDirtyScope;
use semio_framework::Severity;
use semio_plugin::{ArtifactView, ConfigView, DslValue, Effect, Emit, Fault, FileActionSpec, MediaError, NaturalFileNotice, NaturalFileStream, RequestId, NATURAL_FILE_PORT};
use semio_s_artifact_bim_model_tests::editor::bim::config::{BimConfig, BimConfigMutation};
use std::collections::{BTreeMap, BTreeSet};
use value_derive::{FromValue, ToValue};
use semio_s_artifact_bim_model_move_storey::editor::bim::clipboard::{admitted, OVERSIZE};

/// 🪪️ The action that takes the file.
pub const ACTION: &str = "importIssues";
/// 📎️ The extensions of a BCF container.
pub const ACCEPT: &str = ".bcf,.bcfzip";
/// 🧷️ The media type the file is declared with.
pub const MEDIA_TYPE: &str = "application/zip";
/// 📏️ The largest BCF file taken; its snapshot images are never inflated.
pub const MAXIMUM_BYTES: u32 = 64 * 1024 * 1024;
/// 📎️ The declaration of the file the action reads.
pub const FILE_ACTION: FileActionSpec = FileActionSpec { action: ACTION, accept: ACCEPT, media_type: MEDIA_TYPE, maximum_bytes: MAXIMUM_BYTES };

#[derive(semio_framework_value::RetireOwned, Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord)]
#[dsl(keyword = "import-issues")]
pub struct ImportIssues {
    /// 🔘️ The state a toggle that triggers the import reports; the import ignores it.
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub pressed: Option<bool>,
}

pub fn handle(_payload: &ImportIssues, _doc: &ArtifactView<'_, ModelSnapshot>, _cfg: &ConfigView<'_, BimConfig>, ctx: &mut BimDispatchCtx) -> Result<Emit<ModelMutation, BimConfigMutation>, Fault> {
    let effect = Effect::RequestFileOpen { req: RequestId(0x6269_6d62), accept: ACCEPT.into(), read_as: None, import_action: ACTION.into(), args: None, multiple: false, max_file_bytes: Some(MAXIMUM_BYTES) };
    Ok(Emit { ui_scope: UiDirtyScope::None, ..Emit::effect(effect) })
}

/// 🚧️ Why a BCF file is not taken over.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal {
    Unreadable,
    NoIssues,
    NothingNew,
    TooLarge,
    Unsyncable,
}

impl Refusal {
    /// 🚫️ The fault-notice code the shell words.
    pub fn code(self) -> &'static str {
        match self {
            Self::Unreadable => "bim.bcf.unreadable",
            Self::NoIssues => "bim.bcf.no-issues",
            Self::NothingNew => "bim.bcf.nothing-new",
            Self::TooLarge => "bim.bcf.too-large",
            Self::Unsyncable => "bim.bcf.edit-too-large",
        }
    }

    fn error(self) -> MediaError {
        MediaError::Payload(NATURAL_FILE_PORT.to_string(), self.code().to_string())
    }
}

/// ✅️ The fault-notice code of a finished import, with the placeholders `imported` and `skipped` counting issues.
pub const IMPORTED: &str = "bim.bcf.imported";
/// 🔗️ The fault-notice code of a finished import whose new issues name elements the model does not hold, counted by the placeholder `missing`.
pub const IMPORTED_UNLINKED: &str = "bim.bcf.imported-unlinked";

/// 🌊️ Reads one BCF file in bounded steps and ends in the mutations that take it over into the model it was opened for.
pub struct IssueStream {
    cursor: BcfCursor,
    notice: Option<NaturalFileNotice>,
    known: BTreeMap<String, String>,
    said: BTreeSet<String>,
    resolve: Box<dyn Fn(&str) -> Option<String> + Send>,
}

/// 🌱️ The reader for one file.
pub fn stream(snapshot: &ModelSnapshot) -> Box<dyn NaturalFileStream<Vec<ModelMutation>>> {
    Box::new(IssueStream {
        cursor: BcfCursor::default(),
        notice: None,
        known: snapshot.issues.keys().map(|id| (guid_of(id), id.clone())).collect(),
        said: snapshot.issue_comments.keys().map(|id| guid_of(id)).collect(),
        resolve: Box::new(resolver_of(snapshot)),
    })
}

impl IssueStream {
    fn take(&mut self, document: &Document) -> Result<Vec<ModelMutation>, MediaError> {
        if document.topics.is_empty() {
            return Err(Refusal::NoIssues.error());
        }
        let imported = issues_of(document, &*self.resolve);
        let mut mutations = Vec::new();
        for (id, issue) in imported.issues.iter() {
            if !self.known.contains_key(&guid_of(id)) {
                mutations.push(ModelMutation::CreateIssue(semio_s_artifact_bim_model_mut_any_152::standards::v1::subsets::any::schema::mutations::create_issue::CreateIssue { id: id.clone(), issue: issue.clone() }));
            }
        }
        for (id, comment) in imported.comments.iter() {
            if !self.said.contains(&guid_of(id)) {
                let mut taken = comment.clone();
                if let Some(issue) = self.known.get(&guid_of(&taken.issue)) {
                    taken.issue.clone_from(issue);
                }
                mutations.push(ModelMutation::CreateIssueComment(CreateIssueComment { id: id.clone(), issue_comment: taken }));
            }
        }
        if mutations.is_empty() {
            return Err(Refusal::NothingNew.error());
        }
        if let Err(refused) = admitted(&mutations) {
            self.notice = (refused.code == OVERSIZE).then(|| refused.params.iter().fold(NaturalFileNotice::new(OVERSIZE, Severity::Error), |notice, (name, value)| notice.with(name, value)));
            return Err(Refusal::Unsyncable.error());
        }
        let created = mutations.iter().filter(|mutation| matches!(mutation, ModelMutation::CreateIssue(_))).count();
        let skipped = imported.issues.iter().count() - created;
        let missing: BTreeSet<&str> = document
            .topics
            .iter()
            .filter(|topic| !self.known.contains_key(&guid_of(&topic.guid)))
            .flat_map(|topic| &topic.viewpoints)
            .flat_map(|viewpoint| viewpoint.selection.iter().chain(viewpoint.exceptions.iter().filter(move |_| !viewpoint.default_visibility)))
            .filter(|guid| (self.resolve)(guid.as_str()).is_none())
            .map(String::as_str)
            .collect();
        let notice = if missing.is_empty() { NaturalFileNotice::new(IMPORTED, Severity::Info) } else { NaturalFileNotice::new(IMPORTED_UNLINKED, Severity::Warning).with("missing", &missing.len().to_string()) };
        self.notice = Some(notice.with("imported", &created.to_string()).with("skipped", &skipped.to_string()));
        Ok(mutations)
    }
}

impl NaturalFileStream<Vec<ModelMutation>> for IssueStream {
    fn push(&mut self, chunk: &[u8]) -> Result<(), MediaError> {
        if self.cursor.len().saturating_add(chunk.len()) > MAXIMUM_BYTES as usize {
            return Err(Refusal::TooLarge.error());
        }
        self.cursor.push(chunk);
        Ok(())
    }

    fn finish(&mut self) -> Result<Option<Vec<ModelMutation>>, MediaError> {
        match self.cursor.step() {
            Err(_) => Err(Refusal::Unreadable.error()),
            Ok(None) => Ok(None),
            Ok(Some(document)) => self.take(&document).map(Some),
        }
    }

    fn take_notice(&mut self) -> Option<NaturalFileNotice> {
        self.notice.take()
    }
}
