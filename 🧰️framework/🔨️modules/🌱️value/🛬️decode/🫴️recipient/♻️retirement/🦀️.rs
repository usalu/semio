//! 🧺️ Retires the actual decoder recipient through the shared cursor.
use super::NativeDecodeRetirementRecipient;
use crate::retirement::RetireOwned;
use std::mem::size_of;

impl RetireOwned for NativeDecodeRetirementRecipient {
 fn retirement_ready(&self)->bool{self.close.is_empty()&&self.funding.failure_allocation.is_none()&&self.funding.failure_port.is_none()&&self.funding.failure_ledger.is_none()&&self.funding.failure_verdict.is_none()&&self.funding.failure_protocol_refusal.is_none()&&self.funding.failure_birth.terminal_is_empty()}
 type RetirementCursor=semio_framework_value_retirement_recipient::recipient::NativeDecodeRecipientCursor<Self>;fn retirement_seed(self)->Self::RetirementCursor{Self::RetirementCursor::new(self)}
 fn retirement_birth_bytes(&self)->Option<usize>{self.retirement_ready().then_some(size_of::<Self::RetirementCursor>())}
 fn controlled_retirement_supported()->bool{true}
}

