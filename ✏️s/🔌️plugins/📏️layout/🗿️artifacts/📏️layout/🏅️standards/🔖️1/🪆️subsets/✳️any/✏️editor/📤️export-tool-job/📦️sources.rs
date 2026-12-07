//! 📦️ Defined original export metadata and Drawing read custody.

use semio_framework_job::{OriginalTurnFailure, StepContext};
use semio_framework_value::{RetainedCloneProgress, RetirementDemand, ValueError, ValueRefusalKind};

#[path = "🧾️metadata/🦀️.rs"]
pub mod metadata;
#[path = "🧵️retained/🧩️drawing.rs"]
pub mod drawing;
#[path = "🔗️asset-source/🦀️.rs"]
pub mod asset_source;

pub fn invalid(message:&'static str)->ValueError{ValueError::literal(ValueRefusalKind::InvariantViolated,message)}
pub fn sum(a:RetirementDemand,b:RetirementDemand)->Result<RetirementDemand,ValueError>{Ok(RetirementDemand{copy_bytes:a.copy_bytes.checked_add(b.copy_bytes).ok_or_else(||invalid("export original copy quote overflow"))?,capacity_bytes:a.capacity_bytes.checked_add(b.capacity_bytes).ok_or_else(||invalid("export original capacity quote overflow"))?,release_bytes:a.release_bytes.checked_add(b.release_bytes).ok_or_else(||invalid("export original release quote overflow"))?,depth:a.depth.max(b.depth)})}
pub fn paid<T>(cx:&mut StepContext<'_>,result:Result<T,ValueError>,progress:impl FnOnce(&T)->RetainedCloneProgress)->Result<T,OriginalTurnFailure>{match result{Ok(value)=>{cx.consume_retained(progress(&value))?;Ok(value)},Err(error)=>{cx.consume_retained(error.retained_progress())?;Err(error.into())}}}
