//! 🛂️ Issues only a document read authority from a qualified mounted tool.
#[cfg(test)]
#[path = "original-authority-test.rs"]
mod tests;
use super::DocumentOriginalReadWake;
use semio_plugin_decl_tool_records::ArtifactToolRegistration;
use semio_plugin_decl_views::AppOperationContext;
use semio_framework_job::{Generation, Operation, OperationId, StepContext};
use semio_plugin_actor_host::{Host, RetainedOriginalHost};

/// 🔗️ The current mount's source coordinates before they enter the paid context.
pub struct DocumentOriginalReadAdmission<'a> {
    host: &'a Host,
    wake: Option<&'a DocumentOriginalReadWake>,
    document: &'a str,
    operation: Operation,
    revision: [u8; 32],
    work: (OperationId, Generation),
}

/// 🪪️ A revocable instance epoch scoped to a single mounted document and command.
#[derive(semio_framework_value::RetireOwned)]
pub struct DocumentOriginalReadAuthority {
    host: RetainedOriginalHost,
    wake: Option<DocumentOriginalReadWake>,
    document: [u8; 256],
    length: usize,
    operation: u64,
    generation: u64,
    revision: [u8; 32],
    work_operation: u64,
    work_generation: u64,
}

impl<'a> DocumentOriginalReadAdmission<'a> {
    pub fn for_tool(
        registration: &ArtifactToolRegistration, instance: u32, host: &'a Host,
        document: &'a str, operation: Operation, revision: [u8; 32], wake: Option<&'a DocumentOriginalReadWake>, work: (OperationId, Generation),
    ) -> Option<Self> {
        (registration.permits_document_original_read() && host.instance_id() == instance && !document.is_empty() && document.len() <= 256)
            .then_some(Self { host, wake, document, operation, revision, work })
    }

    pub fn capture(self) -> DocumentOriginalReadAuthority {
        let host = self.host.retained_original_host();
        let length = self.document.len();
        let mut document = [0; 256];
        document[..length].copy_from_slice(self.document.as_bytes());
        DocumentOriginalReadAuthority {
            host, wake: self.wake.map(DocumentOriginalReadWake::alias), document, length, operation: self.operation.operation.0, generation: self.operation.generation.0, revision: self.revision, work_operation: self.work.0 .0, work_generation: self.work.1 .0,
        }
    }
}

impl DocumentOriginalReadAuthority {
    pub fn matches(&self, operation: &AppOperationContext) -> bool {
        self.host.instance_id() == operation.app_instance_id
            && self.operation == operation.operation_id
            && self.generation == operation.generation
            && self.revision == operation.canonical_base_revision
            && self.document() == operation.parent_document_id
    }

    pub(super) fn matches_work(&self, cx: &StepContext<'_>) -> bool {
        self.work_operation == cx.operation().0 && self.work_generation == cx.generation().0
    }

    pub(super) fn current_range_coordinates(&self) -> (u64, u64, [u8; 32]) { (self.operation, self.generation, self.revision) }

    pub(super) fn wake(&self) -> Option<&DocumentOriginalReadWake> { self.wake.as_ref() }

    pub(super) fn host(&self) -> &RetainedOriginalHost { &self.host }

    pub(super) fn document(&self) -> &str {
        std::str::from_utf8(&self.document[..self.length]).expect("mounted document identity originated as UTF-8")
    }
}
