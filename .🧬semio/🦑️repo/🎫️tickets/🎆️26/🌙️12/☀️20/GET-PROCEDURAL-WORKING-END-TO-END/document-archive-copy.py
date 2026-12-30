"""📋️ Ports `CopyDocumentArchive` (engine, store member copy, channel codec) from live: an archive whose document is already kept on
this device loads under the new instance's document identity and keeps its history. The wire change is additive (command tag 52);
the channel version stays 27. Usage: python3 document-archive-copy.py [--check] [tree ...] (default: release27, import27). Every anchor
must occur exactly as often as stated, else nothing is written. The shell half is shell-release-next/50."""
import pathlib
import sys

HOME = pathlib.Path.home()
TREES = [HOME / ".l/3f08/release27", HOME / ".l/3f08/import27"]
OS = "🧰️framework/🛍️products/💻️os/🔨️modules/"
STORE = OS + "🏪️store/"
OPEN = STORE + "🧩️composition/🚪️open/"
HYDRATION = STORE + "🧾️document/📜️history/💧️hydration/"
CHANNEL = OS + "📡️spr/🧵️channel/"
PLUGIN = OS + "🔌️plugin/"
ARCHIVE = PLUGIN + "🗃️document/🗄️document-archive-load/"
DOCS = PLUGIN + "🧵️instance/📄️docs/🦠️envelope/📥️staging/"
EXCHANGE = PLUGIN + "⚛️reactor/🏃️runtime/🔄️exchange/🔀️plugin-exchange/"
EDITS = {}


def edit(path, old, new, count=1):
    EDITS.setdefault(path, []).append((old, new, count))


def before(path, anchor, text, count=1):
    edit(path, anchor, text + anchor, count)


def after(path, anchor, text, count=1):
    edit(path, anchor, anchor + text, count)


INTENT = "semio_plugin_document_media::ArchiveLoadIntent"

# channel
after(CHANNEL + "📨️app-command/🦀️.rs", "pub enum AppCommand {\n", "    /// 📥️ Imports a recursive archive into the target instance's new document identity.\n    CopyDocumentArchive {\n        seq: u64,\n        archive: DocumentArchivePack,\n    },\n")
edit(CHANNEL + "🗜️codec/📤️command-encoder/🦀️.rs", "| AppCommand::MergeDocumentArchive { seq, archive } => {", "| AppCommand::MergeDocumentArchive { seq, archive } | AppCommand::CopyDocumentArchive { seq, archive } => {")
edit(CHANNEL + "🗜️codec/📤️command-encoder/🦀️.rs", "out.byte(if matches!(command, AppCommand::MergeDocumentArchive { .. }) { 43 } else { 32 })?;",
     "out.byte(match command {\n                AppCommand::MergeDocumentArchive { .. } => 43,\n                AppCommand::CopyDocumentArchive { .. } => 52,\n                _ => 32,\n            })?;")
before(CHANNEL + "🗜️codec/📥️command-decoder/🦀️.rs", "        33 => AppCommand::ReadDocumentArchive {", "        52 => AppCommand::CopyDocumentArchive { seq: protocol::read_varint_u64(bytes, &mut pos)?, archive: read_document_archive(bytes, &mut pos).await? },\n")
CURSOR = CHANNEL + "🧩️command-decode/🧭️command-cursor/🦀️.rs"
edit(CURSOR, "32 | 43 => PagedAppCommandDecodeState::LoadDocumentArchive { seq, merge: tag == 43,", "32 | 43 | 52 => PagedAppCommandDecodeState::LoadDocumentArchive { seq, tag,")
edit(CURSOR, "PagedAppCommandDecodeState::LoadDocumentArchive { seq, merge, mut decode } =>", "PagedAppCommandDecodeState::LoadDocumentArchive { seq, tag, mut decode } =>")
edit(CURSOR, "Ok(Some(archive)) => Some(if merge { AppCommand::MergeDocumentArchive { seq, archive } } else { AppCommand::LoadDocumentArchive { seq, archive } }),",
     "Ok(Some(archive)) => Some(match tag {\n                    43 => AppCommand::MergeDocumentArchive { seq, archive },\n                    52 => AppCommand::CopyDocumentArchive { seq, archive },\n                    _ => AppCommand::LoadDocumentArchive { seq, archive },\n                }),")
edit(CURSOR, "self.state = PagedAppCommandDecodeState::LoadDocumentArchive { seq, merge, decode };", "self.state = PagedAppCommandDecodeState::LoadDocumentArchive { seq, tag, decode };", 2)
edit(CURSOR, "| AppCommand::MergeDocumentArchive { archive, .. } => document_archive_into_fields(archive),", "| AppCommand::MergeDocumentArchive { archive, .. } | AppCommand::CopyDocumentArchive { archive, .. } => document_archive_into_fields(archive),")
edit(CHANNEL + "🧩️command-decode/🎟️original/🏗️.rs", "33=>AppCommand::ReadDocumentArchive{seq},", "52=>AppCommand::CopyDocumentArchive{seq,archive:std::mem::take(&mut self.archive)},33=>AppCommand::ReadDocumentArchive{seq},")
OWNER = CHANNEL + "🧩️command-decode/🧾️command-owner/🦀️.rs"
edit(OWNER, "LoadDocumentArchive { seq: u64, merge: bool, decode: PagedDocumentArchiveDecode },", "LoadDocumentArchive { seq: u64, tag: u8, decode: PagedDocumentArchiveDecode },")
edit(OWNER, "| AppCommand::MergeDocumentArchive { archive, .. } = command {", "| AppCommand::MergeDocumentArchive { archive, .. } | AppCommand::CopyDocumentArchive { archive, .. } = command {")

# exhaustive command matches outside the codec
for path in [OS + "🏃️run/🧠️wasmtime-node-host/🦀️.rs"]:
    edit(path, "| AppCommand::MergeDocumentArchive { seq, .. }", "| AppCommand::MergeDocumentArchive { seq, .. }\n        | AppCommand::CopyDocumentArchive { seq, .. }")
edit(OS + "🌉️mcp/🏠️workspace/🧩️artifact-app-frames/🔎️projection/🦀️.rs", "| store::AppCommand::MergeDocumentArchive { seq", "| store::AppCommand::CopyDocumentArchive { seq, .. }\n        | store::AppCommand::MergeDocumentArchive { seq")

# store: a direct member of a copied root is admitted under the new parent identity
REQUEST = OPEN + "🦀️.rs"
after(REQUEST, "    pub owner: ManuallyDrop<Option<OwnerRef>>,\n", "    pub archived_parent_id: ManuallyDrop<Option<String>>,\n")
after(REQUEST, "            owner: ManuallyDrop::new(owner),\n", "            archived_parent_id: ManuallyDrop::new(None),\n")
before(REQUEST, "    /// 🧷️ Binds the request to the replacement slot identity", "    /// 🪢️ Names the source parent of a direct member being copied to the requested owner.\n    pub fn with_archived_parent_id(mut self, parent: String) -> Self {\n        *self.archived_parent_id = Some(parent);\n        self\n    }\n    /// 📦️ The source parent ID, when the request admits a direct member copy.\n    pub fn archived_parent_id(&self) -> Option<&str> { self.archived_parent_id.as_deref() }\n")
edit(REQUEST, "!text(&owner.slot) || !text(&owner.child_id)) {", "!text(&owner.slot) || !text(&owner.child_id)) || self.archived_parent_id().is_some_and(|id| !text(id) || self.owner().is_none_or(|owner| owner.parent.artifact_id == id)) {")
edit(REQUEST, "if self.closing_identity_field < 11 {", "if self.closing_identity_field < 12 {")
after(REQUEST, "drop(self.owner.take());\n", "        drop(self.archived_parent_id.take());\n")
edit(REQUEST, "self.owner.is_none() && self.pages.is_none()", "self.owner.is_none() && self.archived_parent_id.is_none() && self.pages.is_none()")
after(REQUEST, "10 => self.owner.as_mut().map(|value| &mut value.child_id),\n", "            11 => self.archived_parent_id.as_mut(),\n")
after(REQUEST, "10 => owner.map(|value| &value.child_id),\n", "            11 => self.archived_parent_id.as_ref(),\n")
OPERATION = OPEN + "🏭️operation/🦀️.rs"
before(OPERATION, "                let history = self.decoded_history.take().expect(\"decoded history remains retained\");", "                let archived_parent_id = match self.witness.as_mut().unwrap().take_archived_parent_id(cx) { Ok(parent) => parent, Err(diagnostic) => return self.reject(diagnostic) };\n")
before(OPERATION, "                *self.hydration = Some(hydration);", "                let hydration = hydration.with_archived_parent_id(archived_parent_id);\n")
before(OPEN + "📜️history/🗂️dictionary/🦀️.rs", "    pub fn clone_initial_identity(&mut self, cx", "    pub fn take_archived_parent_id(&mut self, cx: &StepContext<'_>) -> Result<Option<String>, MemberOpenDiagnostic> {\n        self.check_step_authority(cx)?;\n        let input = self.owners.as_mut().and_then(|owners| owners.input.as_mut()).ok_or(MemberOpenDiagnostic::Stale)?;\n        let request = input.request.as_mut().ok_or(MemberOpenDiagnostic::Stale)?;\n        Ok(request.archived_parent_id.take())\n    }\n\n")
edit(OPEN + "📜️history/🗂️dictionary/🛂️identity/🦀️.rs", "value.bytes().eq(owner\n                    .parent\n                    .artifact_id\n                    .bytes()\n", "value.bytes().eq(request.archived_parent_id().unwrap_or(&owner.parent.artifact_id).bytes()\n")
after(OPEN + "📜️history/🏭️factory/🦀️.rs", "        self.input.as_mut().ok_or(MemberOpenDiagnostic::Stale)?.initial_identity_allocation_bytes(cx)\n    }\n", "\n    pub fn take_archived_parent_id(&mut self, cx: &StepContext<'_>) -> Result<Option<String>, MemberOpenDiagnostic> {\n        self.input.as_mut().ok_or(MemberOpenDiagnostic::Stale)?.take_archived_parent_id(cx)\n    }\n")

# store: hydration checks the archived owner
SCAN = HYDRATION + "🚶️hydration-step/📦️pack-scan-and-fold/🦀️.rs"
before(SCAN, "impl<P, M> RetainedPersistedDocumentHydration<P, M>", "fn source_owner_matches(source: Option<&OwnerRef>, target: Option<&OwnerRef>, archived_parent: Option<&str>) -> bool {\n    match (source, target, archived_parent) {\n        (Some(source), Some(target), Some(parent)) => source.parent.artifact_id == parent && source.parent.dialect == target.parent.dialect && source.slot == target.slot && source.child_id == target.child_id && target.parent.artifact_id != parent,\n        (source, target, None) => source == target,\n        _ => false,\n    }\n}\n\n")
edit(SCAN, "|| history.schema != *schema || history_owner.as_ref() != self.owner.as_ref() {", "|| history.schema != *schema || !source_owner_matches(history_owner.as_ref(), self.owner.as_ref(), self.archived_parent_id.as_deref()) {")
after(HYDRATION + "🚶️hydration-step/🏁️retirement-and-finish/🦀️.rs", "        retire!(fold);\n", "        retire!(archived_parent_id);\n")
RETIRE = HYDRATION + "🧹️hydration-retirement-drop-and-completion/🦀️.rs"
after(RETIRE, "        original!(owner);\n", "        original!(archived_parent_id);\n", 2)
after(RETIRE, "        if self.owner.is_some() { return Some(\"owner\"); }\n", "        if self.archived_parent_id.is_some() { return Some(\"archived_parent_id\"); }\n")
TYPES = HYDRATION + "🧬️hydration-types-constructors-and-drive/🦀️.rs"
after(TYPES, "    pub owner: ManuallyDrop<Option<OwnerRef>>,\n", "    pub archived_parent_id: ManuallyDrop<Option<String>>,\n")
after(TYPES, "            owner: ManuallyDrop::new(owner),\n", "            archived_parent_id: ManuallyDrop::new(None),\n")
before(TYPES, "    /// 📏️ Quotes the fixed local hydration header", "    /// 🪢️ Retains the validated source parent ID for direct-member copy admission.\n    pub fn with_archived_parent_id(mut self, parent: Option<String>) -> Self {\n        *self.archived_parent_id = parent;\n        self\n    }\n\n")

# plugin: intent and copy root
LOAD = ARCHIVE + "🦀️.rs"
before(LOAD, "/// ⏳️ How long an owner has waited", '''/// 🧭️ How this retained operation applies the archive to the program.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ArchiveLoadIntent {
    Restore,
    Merge,
    Copy,
}

impl ArchiveLoadIntent {
    /// 🔀️ Selects the exact restore or merge command intent.
    pub fn from_merge(merge: bool) -> Self {
        if merge { Self::Merge } else { Self::Restore }
    }
}

/// 🪪️ The original and fresh root identities for one archive copy, retained in the operation frame.
pub struct ArchiveCopyRoot {
    source: [u8; store::MEMBER_OPEN_IDENTITY_BYTES],
    destination: [u8; store::MEMBER_OPEN_IDENTITY_BYTES],
    source_len: usize,
    destination_len: usize,
    destination_generation: u64,
}

impl ArchiveCopyRoot {
    pub fn new(source: &str, destination: &str, destination_generation: u64) -> Option<Self> {
        if source.is_empty() || destination.is_empty() || source == destination { return None; }
        let mut root = Self {
            source: [0; store::MEMBER_OPEN_IDENTITY_BYTES],
            destination: [0; store::MEMBER_OPEN_IDENTITY_BYTES],
            source_len: source.len(),
            destination_len: destination.len(),
            destination_generation,
        };
        root.source.get_mut(..source.len())?.copy_from_slice(source.as_bytes());
        root.destination.get_mut(..destination.len())?.copy_from_slice(destination.as_bytes());
        Some(root)
    }

    pub fn destination_for(&self, parent_id: &str) -> Option<&str> {
        if parent_id.as_bytes() != &self.source[..self.source_len] { return None; }
        std::str::from_utf8(&self.destination[..self.destination_len]).ok()
    }

    pub fn matches_destination(&self, id: &str, generation: u64) -> bool {
        generation == self.destination_generation && id.as_bytes() == &self.destination[..self.destination_len]
    }
}

''')
edit(LOAD, "    pub merge: bool,\n", "    pub intent: ArchiveLoadIntent,\n    pub copy_root: Option<ArchiveCopyRoot>,\n")
edit(LOAD, "            merge: false,\n", "            intent: ArchiveLoadIntent::Restore,\n            copy_root: None,\n")
before(LOAD, "    /// 🔀️ Whether a read-back merge decoded its log", "    /// 🔀️ Whether this operation joins history into the existing document.\n    pub fn is_merge(&self) -> bool {\n        self.intent == ArchiveLoadIntent::Merge\n    }\n\n")
edit(LOAD, "!self.merge && !self.terminal() && self.terminal_target.is_none()", "!self.is_merge() && !self.terminal() && self.terminal_target.is_none()")
edit(LOAD, "pub fn take_ingress(&mut self, handle: ArtifactEnvelopeDecodeOperationHandle, actor: ActorId) ->", "pub fn take_ingress(&mut self, handle: ArtifactEnvelopeDecodeOperationHandle, actor: ActorId, copy_parent: Option<&str>) ->")
edit(LOAD, "        let owner = store::OwnerRef {\n", "        let mut owner = store::OwnerRef {\n")
edit(LOAD, "        let request = match store::MemberOpenRequest::new(handle.operation, handle.generation, u64::MAX, reference.clone(), Some(owner.clone()), pages, actor).with_replacement(semio_framework_job::ReplacementIdentity::new(handle.operation.0, handle.operation, handle.generation)).admit(1) {\n",
     "        let archived_parent = copy_parent.map(|id| std::mem::replace(&mut owner.parent.artifact_id, id.to_owned()));\n        let request = store::MemberOpenRequest::new(handle.operation, handle.generation, u64::MAX, reference.clone(), Some(owner.clone()), pages, actor).with_replacement(semio_framework_job::ReplacementIdentity::new(handle.operation.0, handle.operation, handle.generation));\n        let request = match archived_parent {\n            Some(id) => request.with_archived_parent_id(id),\n            None => request,\n        };\n        let request = match request.admit(1) {\n")
edit(PLUGIN + "🗃️document/🦀️.rs", "pub use document_archive_load::{", "pub use document_archive_load::{ArchiveCopyRoot, ArchiveLoadIntent, ")

after(PLUGIN + "🧵️instance/📄️docs/🦀️.rs", "pub use semio_plugin_instance_docs_envelope::projection_mount;\n", "pub use semio_plugin_document_media::ArchiveLoadIntent;\n")

# plugin: admission
JOBS = DOCS + "🦠️envelope-jobs/🦀️.rs"
edit(JOBS, "merge: bool, picker_authority:", "intent: " + INTENT + ", picker_authority:")
edit(JOBS, "        if let Some((mount,id,_,source,_))=picker_authority { if merge||pages.is_some()", "        let merge = intent == " + INTENT + "::Merge;\n        if let Some((mount,id,_,source,_))=picker_authority { if intent != " + INTENT + "::Restore||pages.is_some()")
edit(JOBS, "entry.merge == merge && entry.picker_authority", "entry.intent == intent && entry.picker_authority")
edit(JOBS, "}, |active: ActiveDocumentArchiveLoad<A::Snapshot,A::Mutation>| {", "}, |mut active: ActiveDocumentArchiveLoad<A::Snapshot,A::Mutation>| {\n                    active.intent = intent;")
edit(JOBS, "active.merge = merge;", "active.intent = intent;")
edit(PLUGIN + "🧵️instance/🧾️typed-operations/📥️staging/📬️publication/📬️typed-operation-unit/🦀️.rs", "&mut picker.archive_admission, false, Some(authority), cx)?", "&mut picker.archive_admission, semio_plugin_instance_docs::ArchiveLoadIntent::Restore, Some(authority), cx)?")
edit(DOCS + "⏪️time-travel/🦀️.rs", "!load.merge && !load.terminal()", "!load.is_merge() && !load.terminal()")
MEMBERS = PLUGIN + "🧵️instance/🪢️members/📥️staging/🗃️document-load/🦀️.rs"
edit(MEMBERS, "        merge: bool, cx: &mut semio_framework_job::StepContext<'_>,", "        intent: " + INTENT + ", cx: &mut semio_framework_job::StepContext<'_>,")
edit(MEMBERS, "admission, merge, None, cx)", "admission, intent, None, cx)")
APP = PLUGIN + "🧵️instance/🔌️plugin-app-impl/🦀️.rs"
edit(APP, "archive,Some(pages),admission,false,cx)}", "archive,Some(pages),admission," + INTENT + "::Restore,cx)}")
edit(APP, "archive,None,admission,false,cx)}", "archive,None,admission," + INTENT + "::Restore,cx)}")
edit(APP, "archive,None,admission,true,cx)}", "archive,None,admission," + INTENT + "::Merge,cx)}")
before(APP, "    fn begin_document_archive_merge(&mut self,operation:u64", "    fn begin_document_archive_copy(&mut self, operation: u64, archive: &mut protocol::DocumentArchivePack, pages: Option<&mut protocol::channel::archive_ingress::DocumentArchiveParentPages>, admission: &mut semio_plugin_document_media::OriginalDocumentArchiveAdmission, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {\n        self.members_ctx().begin_document_archive_load(operation, archive, pages, admission, " + INTENT + "::Copy, cx)\n    }\n")
edit(APP, "is_some_and(|load| !load.merge)", "is_some_and(|load| !load.is_merge())")
before(PLUGIN + "⚛️reactor/🔌️app/🦀️.rs", "    /// 🎟️ Transfers one recursive archive owner into a fixed operation slot before decode.\n", """    /// 📥️ Imports an archive into the target instance's new document identity.
    fn begin_document_archive_copy(
        &mut self, _operation: u64, _archive: &mut protocol::DocumentArchivePack,
        _pages: Option<&mut protocol::channel::archive_ingress::DocumentArchiveParentPages>,
        _admission: &mut semio_plugin_document_media::OriginalDocumentArchiveAdmission,
        _cx: &mut semio_framework_job::StepContext<'_>,
    ) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
        Err(document_load_fault(DOCUMENT_LOAD_UNAVAILABLE_CODE, "document archive copying is unavailable for this app").into())
    }

""")

# plugin: maintenance ladder
LADDER = DOCS + "🪜️maintenance-ladder/🦀️.rs"
edit(LADDER, "use semio_plugin_document_media::{STORE_REPLACEMENT_STAGES, ", "use semio_plugin_document_media::{STORE_REPLACEMENT_STAGES, ArchiveCopyRoot, ArchiveLoadIntent, ")
before(LADDER, "        match active.phase {\n            ActiveDocumentArchiveLoadPhase::DecodeParent => {", "        if active.replacement.is_none() && active.copy_root.as_ref().is_some_and(|root| !root.matches_destination(&stores.store.envelope().id, stores.store.generation_now())) {\n            return Err(missing(\"archive copy target changed during admission\").into());\n        }\n")
edit(LADDER, "active.phase = if active.merge {", "active.phase = if active.is_merge() {")
edit(LADDER, "let discovered = if active.merge {", "let discovered = if active.is_merge() {")
before(LADDER, "                active.head = verified_history_head::<A::Snapshot>(", '''                if active.intent == ArchiveLoadIntent::Copy {
                    let history = active.decoded_history.as_mut().ok_or_else(|| missing("copy source history is absent"))?;
                    let target = stores.store.envelope();
                    let dialect = A::DIALECT;
                    let valid_source = history.composition.as_ref().is_some_and(|composition| {
                        composition.owner.is_none() && composition.dialect.as_ref().is_some_and(|(kind, standard, subset)| {
                            kind == dialect.artifact_kind && standard == dialect.standard.0 && subset == dialect.subset.0
                        })
                    });
                    if !valid_source || target.owner.is_some() || history.schema != A::DOCUMENT_SCHEMA {
                        return Err(missing("archive copy requires a root with the program's document schema and dialect").into());
                    }
                    let destination = target.id.as_str();
                    let root = ArchiveCopyRoot::new(&history.doc_id, destination, stores.store.generation_now()).ok_or_else(|| missing("archive copy requires distinct bounded document identities"))?;
                    let progress = RetainedCloneProgress {
                        copied_items: 1,
                        copied_bytes: std::mem::size_of::<ArchiveCopyRoot>() + destination.len(),
                        retained_capacity_bytes: destination.len(),
                        released_bytes: history.doc_id.capacity(),
                    };
                    if grant.maximum_copy_bytes < progress.copied_bytes || grant.maximum_capacity_bytes < progress.retained_capacity_bytes || grant.maximum_release_bytes < progress.released_bytes {
                        return Ok(PluginLifecycleStep::Progress(empty));
                    }
                    cx.consume_retained(progress)?;
                    cx.consume_fuel(1);
                    history.doc_id = destination.to_owned();
                    active.copy_root = Some(root);
                    active.phase = ActiveDocumentArchiveLoadPhase::HydrateParent;
                    return Ok(PluginLifecycleStep::Progress(progress));
                }
''')
edit(LADDER, "let ingress = match active.member.as_mut().ok_or_else(|| missing(\"recursive document archive active member owner is absent\"))?.take_ingress(handle, stores.store.local_actor_id().clone()) {",
     '''let member = active.member.as_mut().ok_or_else(|| missing("recursive document archive active member owner is absent"))?;
                let parent = &member.entry.as_ref().ok_or_else(|| missing("recursive archive member entry is absent"))?.owner.parent;
                let copy_parent = active.copy_root.as_ref().and_then(|root| root.destination_for(&parent.artifact_id));
                if let Some(destination) = copy_parent {
                    let dialect = A::DIALECT;
                    if parent.artifact_kind != dialect.artifact_kind || parent.standard != dialect.standard.0 || parent.subset != dialect.subset.0 {
                        return Err(missing("owned archive member names a different source root dialect").into());
                    }
                    let bytes = 2 * destination.len();
                    if cx.should_yield() || grant.maximum_items == 0 || grant.maximum_copy_bytes < bytes || grant.maximum_capacity_bytes < bytes {
                        return Ok(PluginLifecycleStep::Progress(empty));
                    }
                    cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, retained_capacity_bytes: bytes, ..empty })?;
                    cx.consume_fuel(1);
                }
                let ingress = match member.take_ingress(handle, stores.store.local_actor_id().clone(), copy_parent) {''')
edit(DOCS + "🚪️ingress/🦀️.rs", "pending.take_ingress(handle, stores.store.local_actor_id().clone())", "pending.take_ingress(handle, stores.store.local_actor_id().clone(), None)")
edit(PLUGIN + "🪜️maintenance-ladder/🦀️.rs", "load.merge, load.terminal()", "load.is_merge(), load.terminal()")

# plugin: exchange
edit(EXCHANGE + "🦀️.rs", "protocol::AppCommand::LoadDocumentArchive { .. } => {if !arm_load_document_archive(", "protocol::AppCommand::LoadDocumentArchive { .. } | protocol::AppCommand::CopyDocumentArchive { .. } => {if !arm_load_document_archive(")
COMMANDS = EXCHANGE + "📦️document-archive-commands/🦀️.rs"
edit(COMMANDS, "    let protocol::AppCommand::LoadDocumentArchive { seq, archive } = command else { unreachable!(\"arm_load_document_archive is dispatched only for its own command\") };\n    let seq=*seq;\n",
     "    let (seq, archive, copy) = match command {\n        protocol::AppCommand::LoadDocumentArchive { seq, archive } => (*seq, archive, false),\n        protocol::AppCommand::CopyDocumentArchive { seq, archive } => (*seq, archive, true),\n        _ => unreachable!(\"archive loading is dispatched only for its own commands\"),\n    };\n")
edit(COMMANDS, "        let admitted = match parent {\n            Some(pages) => instance.app.begin_command_document_archive_load(seq, archive, pages, admission, cx)?,\n            None => instance.app.begin_document_archive_load(seq, archive, admission, cx)?,\n        };\n",
     "        let admitted = if copy {\n            instance.app.begin_document_archive_copy(seq, archive, parent, admission, cx)?\n        } else {\n            match parent {\n                Some(pages) => instance.app.begin_command_document_archive_load(seq, archive, pages, admission, cx)?,\n                None => instance.app.begin_document_archive_load(seq, archive, admission, cx)?,\n            }\n        };\n")

# laws
after(LOAD, "#[cfg(test)]\n#[path = \"🧪️tests/⚠️fault-once/🦀️.rs\"]\nmod fault_once_laws;\n", "\n#[cfg(test)]\n#[path = \"🧪️tests/🔀️intent/🦀️.rs\"]\nmod intent_laws;\n")
NEW = {}
NEW[ARCHIVE + "🧪️tests/🔀️intent/🦀️.rs"] = '''//! 🔀️ Archive command identity keeps restore, merge and copy distinct, and a copy remaps only the selected root.
use super::{ArchiveCopyRoot, ArchiveLoadIntent};

#[test]
fn command_intent_matches_only_its_exact_recipient() {
    let rows: Vec<serde_json::Value> = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    for row in rows {
        let intent = match row["intent"].as_str().unwrap() {
            "Restore" => ArchiveLoadIntent::Restore,
            "Merge" => ArchiveLoadIntent::Merge,
            "Copy" => ArchiveLoadIntent::Copy,
            _ => panic!("unknown archive intent"),
        };
        assert_eq!(intent == ArchiveLoadIntent::from_merge(row["merge"].as_bool().unwrap()), row["matches"].as_bool().unwrap());
    }
}

#[test]
fn archive_copy_only_remaps_the_selected_root_to_a_fresh_identity() {
    assert!(ArchiveCopyRoot::new("", "copy", 9).is_none());
    assert!(ArchiveCopyRoot::new("source", "", 9).is_none());
    assert!(ArchiveCopyRoot::new("source", "source", 9).is_none());

    let root = ArchiveCopyRoot::new("source", "copy", 9).expect("fresh root identity");
    assert_eq!(root.destination_for("source"), Some("copy"));
    assert_eq!(root.destination_for("source/child"), None);
    assert_eq!(root.destination_for("copy"), None);
    assert!(root.matches_destination("copy", 9));
    assert!(!root.matches_destination("copy", 8));
    assert!(!root.matches_destination("source", 9));
}
'''
NEW[ARCHIVE + "🧪️tests/🔀️intent/🔣️.json"] = '[\n  {\n    "intent": "Restore",\n    "merge": false,\n    "matches": true\n  },\n  {\n    "intent": "Restore",\n    "merge": true,\n    "matches": false\n  },\n  {\n    "intent": "Merge",\n    "merge": false,\n    "matches": false\n  },\n  {\n    "intent": "Merge",\n    "merge": true,\n    "matches": true\n  },\n  {\n    "intent": "Copy",\n    "merge": false,\n    "matches": false\n  },\n  {\n    "intent": "Copy",\n    "merge": true,\n    "matches": false\n  }\n]\n'
NEW[HYDRATION + "🚶️hydration-step/📦️pack-scan-and-fold/🔣️copy-owner.json"] = '[\n  {\n    "sourceParent": "old",\n    "sourceSlot": "graph",\n    "sourceChild": "child",\n    "sourceSubset": "*",\n    "destinationParent": "new",\n    "archivedParent": "old",\n    "accepted": true\n  },\n  {\n    "sourceParent": "old",\n    "sourceSlot": "graph",\n    "sourceChild": "child",\n    "sourceSubset": "*",\n    "destinationParent": "new",\n    "archivedParent": "other",\n    "accepted": false\n  },\n  {\n    "sourceParent": "old",\n    "sourceSlot": "other",\n    "sourceChild": "child",\n    "sourceSubset": "*",\n    "destinationParent": "new",\n    "archivedParent": "old",\n    "accepted": false\n  },\n  {\n    "sourceParent": "old",\n    "sourceSlot": "graph",\n    "sourceChild": "other",\n    "sourceSubset": "*",\n    "destinationParent": "new",\n    "archivedParent": "old",\n    "accepted": false\n  },\n  {\n    "sourceParent": "old",\n    "sourceSlot": "graph",\n    "sourceChild": "child",\n    "sourceSubset": "other",\n    "destinationParent": "new",\n    "archivedParent": "old",\n    "accepted": false\n  },\n  {\n    "sourceParent": "old",\n    "sourceSlot": "graph",\n    "sourceChild": "child",\n    "sourceSubset": "*",\n    "destinationParent": "old",\n    "archivedParent": "old",\n    "accepted": false\n  },\n  {\n    "sourceParent": "old",\n    "sourceSlot": "graph",\n    "sourceChild": "child",\n    "sourceSubset": "*",\n    "destinationParent": "old",\n    "archivedParent": null,\n    "accepted": true\n  }\n]\n'
COPY_OWNER_LAW = '''
#[cfg(test)]
mod copy_owner_tests {
    use super::*;

    #[test]
    fn direct_rebind_checks_every_source_owner_component() {
        let cases: serde_json::Value = serde_json::from_str(include_str!("🔣️copy-owner.json")).unwrap();
        for row in cases.as_array().unwrap() {
            let dialect = |subset: &str| semio_framework_artifact_reference::ArtifactDialect { artifact_kind: "s.test".into(), standard: "1".into(), subset: subset.into() };
            let source = OwnerRef { parent: ArtifactRef { artifact_id: row["sourceParent"].as_str().unwrap().into(), dialect: dialect(row["sourceSubset"].as_str().unwrap()) }, slot: row["sourceSlot"].as_str().unwrap().into(), child_id: row["sourceChild"].as_str().unwrap().into() };
            let target = OwnerRef { parent: ArtifactRef { artifact_id: row["destinationParent"].as_str().unwrap().into(), dialect: dialect("*") }, slot: "graph".into(), child_id: "child".into() };
            assert_eq!(source_owner_matches(Some(&source), Some(&target), row["archivedParent"].as_str()), row["accepted"].as_bool().unwrap(), "{row}");
        }
        assert!(!source_owner_matches(None, None, Some("old")));
    }
}
'''
APPENDED = {SCAN: COPY_OWNER_LAW}


def planned(tree):
    """🧾️ Every new file text of one tree, failing before any write."""
    out = {}
    for relative, edits in EDITS.items():
        path = tree / relative
        text = path.read_text()
        for old, new, count in edits:
            if text.count(old) != count:
                raise SystemExit(f"{path}: anchor {old[:90]!r} occurs {text.count(old)} times, expected {count}")
            text = text.replace(old, new)
        if relative in APPENDED:
            if "mod copy_owner_tests" in text:
                raise SystemExit(f"{path}: the law is already there")
            text += APPENDED[relative]
        out[path] = text
    for relative, text in NEW.items():
        path = tree / relative
        if path.exists() and path.read_text() != text:
            raise SystemExit(f"{path}: already exists with other content")
        out[path] = text
    return out


trees = [argument for argument in sys.argv[1:] if argument != "--check"]
plans = [planned(pathlib.Path(tree)) for tree in (trees or TREES)]
if "--check" not in sys.argv:
    for plan in plans:
        for path, text in plan.items():
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(text)
print(f"{'checked' if '--check' in sys.argv else 'applied'} {sum(len(plan) for plan in plans)} files in {len(plans)} trees")
