//! 📥️ Flow host receiving: the original completed-preview and evaluation-reply receivers that fold one decoded answer into a retained evaluation session.

use neural_engine as neural;
use protocol::causal::transition::HistoryFoldIndex;
use semio_framework_value::{RetirementDemand, ValueError, ValueRefusalKind, retained_clone::{RetainedCloneGrant, RetainedCloneProgress, RetainedCloneStep}, retirement::{RetireOwned, controlled::ControlledRetirement}};
use semio_os_flow_host_preview_status::{PreviewEvalPhase, PreviewEvalProgress, PreviewTessellatePhase, PreviewTessellateProgress};
use semio_os_flow_host_session::{flow_eval_window_key, FlowEvalSession, FlowPreviewMesh};
use neural::Dictionary;

#[path = "../📥️preview/🦀️.rs"]
pub mod preview_receiving;
pub use preview_receiving::{FlowPreviewCompletedAddress, FlowPreviewCompletedReceiver, FlowPreviewCompletedIntakeSource, FlowPreviewLedgerFold};
#[path = "../📥️evaluation/🦀️.rs"]
pub mod evaluation_receiving;
pub use evaluation_receiving::{FlowEvaluationReplyAddress, FlowEvaluationReplyReceiver, FlowEvaluationReplyIntakeSource};
