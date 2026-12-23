//! 🥣️ Companion tests of `semio-framework-replication-mutation-messages`: companion tests of replication mutation messages: publication, retire, compose, accumulate, concat, clamp and copy laws.
#![cfg(test)]

pub use semio_framework_replication_mutation_messages::*;

#[path = "."]
mod w_message_publication_tests {
    pub use semio_framework_replication_mutation_messages::message_publication::*;
    use semio_framework_replication_mutation_messages::{FinalMessageSelection, MessageCopyCursor, MutationMessage, MutationMessageLedgerRetirement};
    use semio_framework_value::{ErasedSnapshotRetirement, RetirementDemand, ValueError, ValueRefusalKind, retained_clone::{RetainedCloneGrant, RetainedCloneProgress, RetainedCloneStep}};
    use std::mem::{ManuallyDrop, size_of};
    use join::MutationMessagePublicationJoin;
    use borrowed::MutationMessageBorrowedPublication;
    #[path = "../../📤️publication/🧪️tests/🦀️.rs"]
    mod tests;
}
#[path = "."]
mod w_message_ledger_retirement_tests {
    pub use semio_framework_replication_mutation_messages::message_ledger_retirement::*;
    use semio_framework_replication_conflict::{EditMessages, MutationReplayOutcome};
    use semio_framework_replication_mutation::MutationMessage;
    use semio_framework_replication_mutation_messages::MutationMessageRetirement;
    use semio_framework_value::{ErasedSnapshotRetirement, RetirementDemand, ValueError, ValueRefusalKind, retained_clone::{RetainedCloneGrant, RetainedCloneProgress, RetainedCloneStep}};
    use std::mem::{ManuallyDrop, size_of};
    #[path = "../../♻️retire/🧪️tests/🦀️.rs"]
    mod tests;
}
#[path = "."]
mod w_message_composition_tests {
    pub use semio_framework_replication_mutation_messages::message_composition::*;
    use semio_framework_replication_mutation::{MutationMessage, MUTATION_MESSAGE_ENTRY_BYTES, MUTATION_MESSAGE_OWNER_BYTES, MUTATION_MESSAGE_TARGET_BYTES};
    use semio_framework_diagnostic::Severity;
    use semio_framework_value::{paged::Utf8Text, ValueError, retained_clone::{RetainedCloneGrant, RetainedCloneProgress, RetainedCloneStep}};
    use std::mem::{ManuallyDrop, size_of};
    #[path = "../../🧵️compose/🧪️tests/🦀️.rs"]
    mod tests;
}
#[path = "."]
mod w_message_accumulation_tests {
    pub use semio_framework_replication_mutation_messages::message_accumulation::*;
    use semio_framework_replication_mutation::MutationMessage;
    use semio_framework_replication_conflict::MutationReplayOutcome;
    use semio_framework_value::{retained_clone::{RetainedCloneGrant, RetainedCloneProgress}, RetainedAllocationEffect, ValueError};
    use semio_framework_value_persistent::list::PagedList;
    use std::mem::{size_of, ManuallyDrop};
    #[path = "../../📦️accumulate/🧪️tests/🦀️.rs"]
    mod tests;
}
#[path = "."]
mod w_replay_retirement_tests {
    pub use semio_framework_replication_mutation_messages::replay_retirement::*;
    use semio_framework_value::{ArtifactOwnedValueRetirementFactory, ErasedSnapshotRetirement};
    use semio_framework_value::{OriginalRetirementFailure, OriginalRetirementPoll, RetainedAllocationEffect, RetainedWorkOutcome, RetainedWorkPoll, RetirementPollExit, ValueError, ValueRefusalKind, RetirementDemand, FactoryAuthority, close_factory_ticket, factory_ticket_demands, retained_clone::{RetainedCloneGrant, RetainedCloneProgress, RetainedCloneStep}, };
    use semio_framework_value_persistent::list::PagedList;
    use std::{mem::{ManuallyDrop,size_of},sync::Arc};
    #[path = "../../../♻️retirement/🧪️tests/🔬️unit/🦀️.rs"]
    mod tests;
}
#[path = "."]
mod w_message_concat_tests {
    pub use semio_framework_replication_mutation_messages::message_concat::*;
    use semio_framework_replication_mutation_messages::{MutationMessage, MutationMessageRetirement};
    use semio_framework_value::{RetirementDemand, ValueError, ValueRefusalKind, retained_clone::{RetainedCloneGrant, RetainedCloneProgress, RetainedCloneStep}};
    use std::mem::{ManuallyDrop, size_of};
    #[path = "../../🔗️concat/🧪️tests/🦀️.rs"]
    mod tests;
}
#[path = "."]
mod w_prepared_retirement_tests {
    pub use semio_framework_replication_mutation_messages::prepared::retirement::*;
    use semio_framework_replication_mutation_messages::ArtifactReplayRetirementFactory;
    use semio_framework_value::{ErasedSnapshotRetirement,OriginalRetirementFailure,OriginalRetirementPoll,RetainedAllocationEffect,RetainedWorkOutcome,RetainedWorkPoll,RetirementDemand,ValueError,ValueRefusalKind,retained_clone::{RetainedCloneProgress,RetainedCloneStep},retirement::{frame::admit_retirement_frame as admit_artifact_retirement}};
    use semio_framework_value::retirement::RetireOwned;
    #[path = "../../../🧳️prepared/♻️retirement/🧪️tests/🦀️.rs"]
    mod tests;
}
#[path = "."]
mod w_message_selection_tests {
    pub use semio_framework_replication_mutation_messages::message_selection::*;
    use semio_framework_replication_mutation::{MutationMessage, MUTATION_MESSAGE_ENTRY_BYTES, MUTATION_MESSAGE_OWNER_BYTES, MUTATION_MESSAGE_TARGET_BYTES};
    use semio_framework_diagnostic::Severity;
    use semio_framework_value::{retained_clone::{RetainedCloneGrant, RetainedCloneProgress}, RetainedAllocationEffect, ValueError, ValueRefusalKind};
    use std::mem::{ManuallyDrop, size_of};
    #[path = "../../✂️clamp/🧪️tests/🦀️.rs"]
    mod tests;
}
#[path = "."]
mod w_message_copy_tests {
    pub use semio_framework_replication_mutation_messages::message_copy::*;
    use semio_framework_replication_mutation::MutationMessage;
    use semio_framework_replication_mutation_messages::MutationMessageRetirement;
    use semio_framework_value::{ErasedSnapshotRetirement, ValueError, ValueRefusalKind, retained_clone::{RetainedCloneGrant, RetainedCloneProgress, RetainedCloneStep}};
    use std::mem::{ManuallyDrop,size_of};
    #[path = "../../📋️copy/🧪️tests/🔬️unit/🦀️.rs"]
    mod tests;
}
