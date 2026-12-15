//! 🪪️ The app-independent tool registration records: publication lanes and contracts, the exact registration, its public projection and the natural source tool contract.
use crate::ToolOwnerWitness;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum ArtifactToolPublicationLane {
    HostOnly,
    Artifact,
    Config,
    Draft,
    Presence,
    Transient,
    WindowConfig,
    WindowTransient,
    Child,
    /// 🕹️ This tool's emit may carry [`InteractionWrite`]s — the framework-owned selection lane
    /// (`interaction_store`, `HistoryLane::Interaction`). Never a document/config lane: it is
    /// persisted-local and excluded from undo/redo by declaration.
    Interaction,
    /// 🪶️ This tool's emit may carry window-owned ephemeral writes: latest-wins transient replacements with no journal row and no persistence.
    EphemeralWrite,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ArtifactToolPublicationContract {
    pub tool_id: &'static str,
    pub lanes: &'static [ArtifactToolPublicationLane],
}

#[derive(Clone)]
pub struct ArtifactToolRegistration {
    pub owner: ToolOwnerWitness,
    pub key: semio_framework::ToolFactoryKey,
    pub schema_id: String,
    pub contract: semio_framework::ToolExecutionContract,
    pub factory_type_id: std::any::TypeId,
    pub factory_type_name: &'static str,
    pub publication_lanes: &'static [ArtifactToolPublicationLane],
    pub latest_wins_target: for<'a> fn(&'a dyn std::any::Any) -> Option<&'a str>,
    pub latest_wins_command_disposer: fn() -> Option<Box<dyn std::any::Any + Send>>,
    pub document_original_read: bool,
}

impl ArtifactToolRegistration {
    /// 📥️ Reports the read authority explicitly declared by the exact registered factory.
    pub fn permits_document_original_read(&self) -> bool { self.document_original_read }
}

/// 🧾️ Public predecode projection of one exact app-contributed registration. It contains no
/// factory handle and therefore cannot grant execution authority by itself.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ArtifactToolPublicContract {
    pub owner: ToolOwnerWitness,
    pub controller_id: String,
    pub tool_id: String,
    pub schema_id: String,
    pub max_raw_wire_bytes: usize,
    pub publication_lanes: &'static [ArtifactToolPublicationLane],
}

impl semio_framework_value::retirement::RetireOwned for ArtifactToolRegistration{
 type RetirementCursor=<(semio_framework::ToolFactoryKey,String) as semio_framework_value::retirement::RetireOwned>::RetirementCursor;
 fn retirement_seed(self)->Self::RetirementCursor{use semio_framework_value::retirement::RetireOwned;(self.key,self.schema_id).retirement_seed()}
 fn controlled_retirement_supported()->bool{true}
}
impl semio_framework_value::retirement::RetireOwned for ArtifactToolPublicContract{
 type RetirementCursor=<(String,String,String) as semio_framework_value::retirement::RetireOwned>::RetirementCursor;
 fn retirement_seed(self)->Self::RetirementCursor{use semio_framework_value::retirement::RetireOwned;(self.controller_id,self.tool_id,self.schema_id).retirement_seed()}
 fn controlled_retirement_supported()->bool{true}
}

/// 🛤️ Internal factory key for the registered, paid paged natural-file route.
pub const NATURAL_SOURCE_TOOL_ID: &str = "import-natural-source";
/// 🗝️ Exact payload schema admitted by the paged natural-file factory.
pub const NATURAL_SOURCE_TOOL_SCHEMA: &str = "framework.reserved.import-natural-source.v1";
/// 📏 Bounds retained decoded output and Pack separately from the paid source extent.
pub const NATURAL_SOURCE_TOOL_CONTRACT: semio_framework::ToolExecutionContract =
    semio_framework::ToolExecutionContract::resumable(1, 8_192, 4_096, 33_554_432, 7_500, 1, 1);

/// 📐 The decode contract of a natural file: whichever route delivers its bytes, the retained decoded output is bounded by the natural-source contract, never by the smaller ordinary media ceiling.
pub const fn natural_decode_contract(admitted: semio_framework::ToolExecutionContract) -> semio_framework::ToolExecutionContract {
    let mut contract = admitted;
    if contract.max_output_bytes < NATURAL_SOURCE_TOOL_CONTRACT.max_output_bytes { contract.max_output_bytes = NATURAL_SOURCE_TOOL_CONTRACT.max_output_bytes; }
    contract
}

/// ✅ Checks the purpose-bound request metadata before the paged decoder receives its source.
pub fn admits_paged_natural_request(
    tool_id: &str, schema: &str, contract: semio_framework::ToolExecutionContract, raw_wire_bytes: usize,
) -> bool {
    tool_id == NATURAL_SOURCE_TOOL_ID && schema == NATURAL_SOURCE_TOOL_SCHEMA
        && contract == NATURAL_SOURCE_TOOL_CONTRACT && raw_wire_bytes == 0
}

