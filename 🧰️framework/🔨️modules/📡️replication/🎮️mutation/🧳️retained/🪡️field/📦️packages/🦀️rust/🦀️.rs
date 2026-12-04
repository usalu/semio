//! 🪡️ Retained field changes glue — wiring only. Domain lives at the owner `🦀️.rs` files.

use semio_framework_value::RetirementDemand;
use semio_framework_value::retained_clone::RetainedCloneGrant;

pub use semio_framework_mutation_diff::ApplyCapability;

/// 📹️ Sparse and record field changes under central grant admission.
#[path = "../../🦀️.rs"]
pub mod field;
pub use field::{owe, settle, settle_exit, left, RetainedFieldPreparation, RetainedFieldChange, RetainedRecordChange, RetainedRecordChangeField, RetainedRecordFieldProjection, RetainedRecordFieldChange, RetainedRecordChangeOwner, boxed_record_field, RetainedFieldInstallFrame, RetainedFieldInstallContext, RetainedFieldProducer, RetainedFieldProducerContext};

/// 🎟️ Independent five-axis admission precedes every action.
pub fn retained_mutation_demand_fits(d:RetirementDemand,g:RetainedCloneGrant)->bool{g.maximum_items>0&&g.maximum_copy_bytes>=d.copy_bytes&&g.maximum_capacity_bytes>=d.capacity_bytes&&g.maximum_release_bytes>=d.release_bytes&&g.maximum_depth>=d.depth}

/// 🪢️ Shared retained reply routing and physical settlement.
#[path="../../🪢️routing/🦀️.rs"]
pub mod routing;
pub use routing::{slot,native_child,polled,conclude,settle_value};
pub use semio_framework_value as value;

/// 🪢️ Quotes the original binding closure without changing its owner.
pub fn binding_demand(binding:&Option<semio_framework_value::retained_clone::RetainedCloneBinding>,body:usize)->Result<RetirementDemand,semio_framework_value::ValueError>{use semio_framework_value::retained_clone::RetainedCloneBinding;Ok(RetirementDemand{copy_bytes:RetainedCloneBinding::copy_demand(binding)?,capacity_bytes:RetainedCloneBinding::capacity_demand(binding,body)?,release_bytes:RetainedCloneBinding::release_demand(binding)?,depth:RetainedCloneBinding::depth_demand(binding)?})}
