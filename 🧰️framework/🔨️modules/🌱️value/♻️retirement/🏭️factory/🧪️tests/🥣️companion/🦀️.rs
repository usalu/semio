//! 🥣️ Companion tests of `semio-framework-value-factory`: companion tests of the retirement factory: owned, vector, construction, shared, boxed and driven laws.
#![cfg(test)]

pub use semio_framework_value_factory::*;

#[path = "."]
mod w_tests {
    use semio_framework_value_control_contract::*;
    use semio_framework_value_control_contract as retained_clone;
    use semio_framework_value_retirement::{retirement_fields_type,retirement_fields_seed,ErasedSnapshotRetirement,OriginalRetirementCloseLoan,OriginalRetirementControl,OriginalRetirementFailure,OriginalRetirementOutcome,OriginalRetirementPoll,RetireOwned,factory_ticket_demands,close_factory_ticket,close_owner,close_owner_original,close_owner_controlled};
    use semio_framework_value_retirement::retirement;
    use retirement::arc_custody::original::SharedOriginalStorage;
    use semio_framework_value_derive::{FactoryPayloadRetirement,RetireOwned};
    use std::{alloc::Layout, sync::Arc, mem::ManuallyDrop, marker::PhantomData};
    use vector::FactoryVectorRetirement;
    use construction::{FactoryRetirementTicket,FactoryProducerReply,FactoryProducerReplyComplete,FactoryChildSlot};
    use construction::permits;
    use shared::{FactorySharedRetirement,ArcRootRetirement};
    use semio_framework_value_testing_allocator as allocation_testing;
    use allocation_testing::observe_retirement_allocations;
    #[path = "../🦀️.rs"]
    mod tests;
}
#[path = "."]
mod w_owned_tests {
    pub use semio_framework_value_factory::owned::*;
    use semio_framework_value_factory::{ArtifactOwnedValueRetirementFactory,ErasedSnapshotRetirement,FactoryAuthority,FactoryRetirement,RetirementDemand,ValueError,ValueRefusalKind,retained_clone::{RetainedCloneGrant,RetainedCloneProgress,RetainedCloneStep,admit_retained_clone_close}};
    use std::{mem::ManuallyDrop,sync::Arc};
    #[path = "../../📦️owned/🧪️tests/🦀️.rs"]
    mod tests;
}
#[path = "."]
mod w_vector_tests {
    pub use semio_framework_value_factory::vector::*;
    use semio_framework_value_factory::{ArtifactOwnedValueRetirementFactory,ErasedSnapshotRetirement,FactoryAuthority,RetirementDemand,ValueError,ValueRefusalKind,RetainedCloneGrant,RetainedCloneProgress,RetainedCloneStep,RetainedWorkOutcome,RetainedWorkPoll,OriginalRetirementPoll,RetainedAllocationEffect,OriginalRetirementCloseLoan,OriginalRetirementControl};
    use std::{mem::ManuallyDrop,sync::Arc};
    #[path = "../../📋️vector/🧪️tests/🦀️.rs"]
    mod tests;
}
#[path = "."]
mod w_construction_tests {
    pub use semio_framework_value_factory::construction::*;
    #[path = "../../🚼️construction/🧪️tests/🦀️.rs"]
    mod tests;
}
#[path = "."]
mod w_shared_tests {
    pub use semio_framework_value_factory::shared::*;
    use semio_framework_value_factory::{ArtifactOwnedValueRetirementFactory,ErasedSnapshotRetirement,RetirementDemand,ValueError,ValueRefusalKind,RetainedCloneGrant,RetainedCloneProgress,RetainedCloneStep,RetainedWorkOutcome,RetainedWorkPoll,OriginalRetirementPoll,RetainedAllocationEffect,OriginalRetirementCloseLoan};
    use semio_framework_value_factory::retirement::arc_custody::original::{SharedOriginalStorage,SharedOriginal};
    use semio_framework_value_control_contract::{OriginalWorkBindingIdentity,OriginalEffectReply,OriginalEffectReplyComplete};
    use std::{mem::ManuallyDrop,sync::Arc};
    use root::ArcRootRetirement;
    #[path = "../../../🔗️arc-custody/🏭️factory/🧪️tests/🦀️.rs"]
    mod tests;
}
#[path = "."]
mod w_boxed_tests {
    pub use semio_framework_value_factory::boxed::*;
    use semio_framework_value_factory::{ArtifactOwnedValueRetirementFactory,ErasedSnapshotRetirement,FactoryAuthority,FactoryRetirement,RetirementDemand,ValueError,ValueRefusalKind,retained_clone::{RetainedCloneGrant,RetainedCloneProgress}};
    use semio_framework_value_factory::retirement::{RetireOwned,RetirementCursor,RetirementStep};
    use semio_framework_value_factory::{OriginalEffectReply,OriginalEffectReplyComplete,OriginalRetirementCloseLoan,OriginalRetirementFailure,RetainedAllocationEffect,owned::OwnedSourceRetirement};
    use std::{mem::ManuallyDrop,sync::Arc};
    #[path = "../../📦️boxed/🧪️tests/🦀️.rs"]
    mod tests;
}
#[path = "."]
mod w_driven {
    use semio_framework_value_control_contract::*;
    use semio_framework_value_control_contract as retained_clone;
    use semio_framework_value_retirement::{retirement_fields_type,retirement_fields_seed,ErasedSnapshotRetirement,OriginalRetirementCloseLoan,OriginalRetirementControl,OriginalRetirementFailure,OriginalRetirementOutcome,OriginalRetirementPoll,RetireOwned,factory_ticket_demands,close_factory_ticket,close_owner,close_owner_original,close_owner_controlled};
    use semio_framework_value_retirement::retirement;
    use retirement::arc_custody::original::SharedOriginalStorage;
    use semio_framework_value_derive::{FactoryPayloadRetirement,RetireOwned};
    use std::{alloc::Layout, sync::Arc, mem::ManuallyDrop, marker::PhantomData};
    use vector::FactoryVectorRetirement;
    use construction::{FactoryRetirementTicket,FactoryProducerReply,FactoryProducerReplyComplete,FactoryChildSlot};
    use construction::permits;
    use shared::{FactorySharedRetirement,ArcRootRetirement};
    use semio_framework_value_testing_allocator as allocation_testing;
    use allocation_testing::observe_retirement_allocations;
    #[path = "../⏱️driven/🦀️.rs"]
    mod driven;
}
