//! 🔑️ Paid same-source image key construction into Draw's paged UTF-8 owner.
use semio_framework_value::{RetainedAllocationEffect,RetainedCloneStep,RetainedWorkOutcome,ValueError,ValueRefusalKind,paged::{PagedUtf8,PagedUtf8AppendCursor}};
use semio_framework_value_control_contract::OriginalSourceTurnIdentity;
pub fn advance(source:OriginalSourceTurnIdentity,identity:&str,cursor:&mut PagedUtf8AppendCursor,target:&mut PagedUtf8<{usize::MAX}>,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<RetainedCloneStep,ValueError>{
 if effect.work_source_turn()!=Some(source){return RetainedWorkOutcome{result:Err(ValueError::literal(ValueRefusalKind::UnsupportedOwner,"SVG image key changed its original source")),work:0}}
 if identity.is_empty()||identity.len()>1024{return RetainedWorkOutcome{result:Err(ValueError::literal(ValueRefusalKind::InvalidValue,"SVG image key refused")),work:0}}
 cursor.advance_funded(identity,target,identity.len(),effect)
}
