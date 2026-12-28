//! 🎟️ Original caller admission of a cancellation lease before producer donation.
use std::mem::ManuallyDrop;
use crate::ToolCancellationLease;
use crate as semio_plugin_operation;

#[doc(hidden)]
pub struct OriginalToolLeaseAdmission {
    pub source:ManuallyDrop<Option<semio_framework_job::OriginalCallerSourceLoan>>,
    pub verb:ManuallyDrop<Option<String>>,
    pub operation:Option<semio_framework_job::Operation>,
    pub document_incarnation:Option<u64>,
    pub lease:ManuallyDrop<Option<ToolCancellationLease>>,
    pub retirement:ManuallyDrop<Option<semio_plugin_operation::ToolCancellationLeaseRetirement>>,
    pub instance:u32,
    pub identity:(semio_framework_job::OperationId,semio_framework_job::Generation,usize),
    pub keyed:bool,
    pub copied:bool,
    pub returning:bool,
}

impl Drop for OriginalToolLeaseAdmission {
    fn drop(&mut self){assert!(std::thread::panicking()||(self.source.is_none()&&self.verb.is_none()&&self.lease.is_none()&&self.retirement.is_none()),"original tool lease admission still retains its issuing source")}
}
