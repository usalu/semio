//! 🗃️ Document archive child and window envelope wire records.
//#region 🔖️ChildPackEntry
/// 🧸️ One owned child's whole persisted envelope, as it travels between host and guest.
/// Composed children are their OWN envelopes with their own `ArtifactVcs` history, so a composing
/// document's own pack+spr (`AppFrame::Document`) is not sufficient to save or restore it — its children
/// would exist only until the process ended. `AppCommand::LoadChildren`/`AppFrame::Children` carry
/// exactly these, keyed the way the parent's `ArtifactChild` handles name them.
#[derive(Clone, Debug, PartialEq)]
#[derive(semio_framework_value::RetireOwned)]
pub struct ChildPackEntry {
    pub slot: String,
    pub child_id: String,
    /// 🎯️ `ArtifactDialect` as its `<kind>@<standard>/<subset>` wire string — the guest needs it to
    /// pick the right `ChildStoreFactory`, and it is not recoverable from the pack bytes alone.
    pub dialect: String,
    /// 📦️ The child's full envelope pack (`encode_document_pack_bytes` framing: pack + spr).
    pub envelope_pack: Vec<u8>,
    /// 🧭️ The owner path of the member that owns this entry (`slot/childId[/slot/childId]*`, `%25` / `%2F` escaped); empty for the document itself. CHANNEL_VERSION 23 wire addition.
    pub owner: String,
}

/// 🪆️ One owned child's CURRENT content as its head snapshot pack (`ArtifactPack::encode_pack`), nested members included — what a
/// reader that composes on read takes beside the parent (design §20.15), e.g. an inference request's `child:<slot>/<childId>` dependency.
#[derive(Clone, Debug, PartialEq, Eq)]
#[derive(semio_framework_value::RetireOwned)]
pub struct ChildHeadPackEntry {
    pub slot: String,
    pub child_id: String,
    /// 🎯️ `ArtifactDialect` as its `<kind>@<standard>/<subset>` wire string.
    pub dialect: String,
    /// 📦️ The child's head snapshot pack.
    pub head_pack: Vec<u8>,
    /// 🧭️ The owner path of the member that owns this entry, as [`ChildPackEntry::owner`]. CHANNEL_VERSION 23 wire addition.
    pub owner: String,
}
//#endregion 🔖️ChildPackEntry
//#region 🔖️WindowConfigPackEntry
/// 🪟️ One concrete window's persisted-local configuration envelope.
#[derive(Clone, Debug, PartialEq)]
#[derive(semio_framework_value::RetireOwned)]
pub struct WindowConfigPackEntry {
    pub window_id: String,
    pub window_kind_id: String,
    pub envelope_pack: Vec<u8>,
}
//#endregion 🔖️WindowConfigPackEntry
