//! 🥣️ Companion tests of `semio-framework-value-retained-clone`: companion tests of the retained clone contract: bulk vector, close frame, effect, dynamic, string cursor, scalar and std collection laws.
#![cfg(test)]

pub use semio_framework_value_retained_clone::*;

#[path = "."]
mod w_retained_clone_bulk_vec_tests {
    pub use semio_framework_value_retained_clone::retained_clone::*;
    use semio_framework_value_retirement::{OriginalRetirementFailure,OriginalRetirementCloseLoan};
    use semio_framework_value_control_contract::*;
    use semio_framework_value_clone_source::{RetainedCloneClose,RetainedEmptyOwner,RetainedCloseSelection,close_retained_binding,RetainedCloneRef,RetainedCloneBinding,RetainedCloneBorrowAuthority,RetainedCloneSourceAdmission,RetainedCloneSourceAdmissionBirth,StagedSourceAdmission,StagedProjectionSelection,OriginalSourceOwner,OriginalSourceMode,RetainedCloneSource,RetainedOwnedProjection,RetainedOwnedProjectionAdmission,RetainedNativeFieldProjection,RetainedNativeArrayIndexProjection,OriginalProjectionContext,OriginalProjectionFrame,OriginalProjectionFramePhase,OriginalProjectionProducer,OriginalProjectionReply,OriginalSourceProjection};
    use semio_framework_value_retained_clone::{ErasedSnapshotRetirement,retirement,retirement::RetireOwned};
    use std::mem::{size_of,ManuallyDrop};
    use alias::{RetainedAlias,RetainedAliasCursor};
    use native_collections::{NativeCollectionClone,NativeCollectionCursor,NativeSortedKey,NativeSortedMap,NativeSortedSet,NativeMapAdmission,NativeSetAdmission};
    use field::RetainedFieldCursor;
    use normal_demands::RetainedCloneDemandCursor;
    use owner::RetainedCloneOwner;
    use clone_and_cursor_traits::*;
    use scalar_cursor::*;
    use array_cursor::*;
    use string_cursor::*;
    use vec_cursor::*;
    use option_cursor::*;
    use box_cursor::*;
    use tuple_cursors::*;
    use semio_framework_value_clone_source_testing::{FixtureSource,FixtureSourceBirth};
    use semio_framework_value_native_clone_engine::{CloneBacking,allocate_clone_storage};
    use semio_framework_value_clone_selection::{ArrayPrefixShape,ArrayPrefixSelection,select_array_prefix};
    #[path = "../../../🚚️bulk-vec/🧪️tests/🦀️.rs"]
    mod bulk_vec_tests;
}
#[path = "."]
mod w_retained_clone_original_close_frame_tests {
    pub use semio_framework_value_retained_clone::retained_clone::*;
    use semio_framework_value_retirement::{OriginalRetirementFailure,OriginalRetirementCloseLoan};
    use semio_framework_value_control_contract::*;
    use semio_framework_value_clone_source::{RetainedCloneClose,RetainedEmptyOwner,RetainedCloseSelection,close_retained_binding,RetainedCloneRef,RetainedCloneBinding,RetainedCloneBorrowAuthority,RetainedCloneSourceAdmission,RetainedCloneSourceAdmissionBirth,StagedSourceAdmission,StagedProjectionSelection,OriginalSourceOwner,OriginalSourceMode,RetainedCloneSource,RetainedOwnedProjection,RetainedOwnedProjectionAdmission,RetainedNativeFieldProjection,RetainedNativeArrayIndexProjection,OriginalProjectionContext,OriginalProjectionFrame,OriginalProjectionFramePhase,OriginalProjectionProducer,OriginalProjectionReply,OriginalSourceProjection};
    use semio_framework_value_retained_clone::{ErasedSnapshotRetirement,retirement,retirement::RetireOwned};
    use std::mem::{size_of,ManuallyDrop};
    use alias::{RetainedAlias,RetainedAliasCursor};
    use native_collections::{NativeCollectionClone,NativeCollectionCursor,NativeSortedKey,NativeSortedMap,NativeSortedSet,NativeMapAdmission,NativeSetAdmission};
    use field::RetainedFieldCursor;
    use normal_demands::RetainedCloneDemandCursor;
    use owner::RetainedCloneOwner;
    use clone_and_cursor_traits::*;
    use scalar_cursor::*;
    use array_cursor::*;
    use string_cursor::*;
    use vec_cursor::*;
    use option_cursor::*;
    use box_cursor::*;
    use tuple_cursors::*;
    use semio_framework_value_clone_source_testing::{FixtureSource,FixtureSourceBirth};
    use semio_framework_value_native_clone_engine::{CloneBacking,allocate_clone_storage};
    use semio_framework_value_clone_selection::{ArrayPrefixShape,ArrayPrefixSelection,select_array_prefix};
    #[path = "../♻️close/🦀️.rs"]
    mod original_close_frame_tests;
}
#[path = "."]
mod w_retained_clone_effect {
    pub use semio_framework_value_retained_clone::retained_clone::*;
    use semio_framework_value_retirement::{OriginalRetirementFailure,OriginalRetirementCloseLoan};
    use semio_framework_value_control_contract::*;
    use semio_framework_value_clone_source::{RetainedCloneClose,RetainedEmptyOwner,RetainedCloseSelection,close_retained_binding,RetainedCloneRef,RetainedCloneBinding,RetainedCloneBorrowAuthority,RetainedCloneSourceAdmission,RetainedCloneSourceAdmissionBirth,StagedSourceAdmission,StagedProjectionSelection,OriginalSourceOwner,OriginalSourceMode,RetainedCloneSource,RetainedOwnedProjection,RetainedOwnedProjectionAdmission,RetainedNativeFieldProjection,RetainedNativeArrayIndexProjection,OriginalProjectionContext,OriginalProjectionFrame,OriginalProjectionFramePhase,OriginalProjectionProducer,OriginalProjectionReply,OriginalSourceProjection};
    use semio_framework_value_retained_clone::{ErasedSnapshotRetirement,retirement,retirement::RetireOwned};
    use std::mem::{size_of,ManuallyDrop};
    use alias::{RetainedAlias,RetainedAliasCursor};
    use native_collections::{NativeCollectionClone,NativeCollectionCursor,NativeSortedKey,NativeSortedMap,NativeSortedSet,NativeMapAdmission,NativeSetAdmission};
    use field::RetainedFieldCursor;
    use normal_demands::RetainedCloneDemandCursor;
    use owner::RetainedCloneOwner;
    use clone_and_cursor_traits::*;
    use scalar_cursor::*;
    use array_cursor::*;
    use string_cursor::*;
    use vec_cursor::*;
    use option_cursor::*;
    use box_cursor::*;
    use tuple_cursors::*;
    use semio_framework_value_clone_source_testing::{FixtureSource,FixtureSourceBirth};
    use semio_framework_value_native_clone_engine::{CloneBacking,allocate_clone_storage};
    use semio_framework_value_clone_selection::{ArrayPrefixShape,ArrayPrefixSelection,select_array_prefix};
    #[path = "../⏱️effect/🦀️.rs"]
    mod effect;
}
#[path = "."]
mod w_retained_clone_dynamic_protocol {
    pub use semio_framework_value_retained_clone::retained_clone::dynamic::*;
    #[path = "../../../🌱️dynamic/🧪️tests/protocol.rs"]
    mod protocol;
}
#[path = "."]
mod w_retained_clone_dynamic_tests {
    pub use semio_framework_value_retained_clone::retained_clone::dynamic::*;
    #[path = "../../../🌱️dynamic/🧪️tests/🦀️.rs"]
    mod tests;
}
#[path = "."]
mod w_retained_clone_string_cursor_tests {
    pub use semio_framework_value_retained_clone::retained_clone::string_cursor::*;
    #[path = "../../🔤️string-cursor/🧪️tests/🦀️.rs"]
    mod tests;
}
#[path = "."]
mod w_retained_clone_scalar_authority_tests {
    pub use semio_framework_value_retained_clone::retained_clone::*;
    use semio_framework_value_retirement::{OriginalRetirementFailure,OriginalRetirementCloseLoan};
    use semio_framework_value_control_contract::*;
    use semio_framework_value_clone_source::{RetainedCloneClose,RetainedEmptyOwner,RetainedCloseSelection,close_retained_binding,RetainedCloneRef,RetainedCloneBinding,RetainedCloneBorrowAuthority,RetainedCloneSourceAdmission,RetainedCloneSourceAdmissionBirth,StagedSourceAdmission,StagedProjectionSelection,OriginalSourceOwner,OriginalSourceMode,RetainedCloneSource,RetainedOwnedProjection,RetainedOwnedProjectionAdmission,RetainedNativeFieldProjection,RetainedNativeArrayIndexProjection,OriginalProjectionContext,OriginalProjectionFrame,OriginalProjectionFramePhase,OriginalProjectionProducer,OriginalProjectionReply,OriginalSourceProjection};
    use semio_framework_value_retained_clone::{ErasedSnapshotRetirement,retirement,retirement::RetireOwned};
    use std::mem::{size_of,ManuallyDrop};
    use alias::{RetainedAlias,RetainedAliasCursor};
    use native_collections::{NativeCollectionClone,NativeCollectionCursor,NativeSortedKey,NativeSortedMap,NativeSortedSet,NativeMapAdmission,NativeSetAdmission};
    use field::RetainedFieldCursor;
    use normal_demands::RetainedCloneDemandCursor;
    use owner::RetainedCloneOwner;
    use clone_and_cursor_traits::*;
    use scalar_cursor::*;
    use array_cursor::*;
    use string_cursor::*;
    use vec_cursor::*;
    use option_cursor::*;
    use box_cursor::*;
    use tuple_cursors::*;
    use semio_framework_value_clone_source_testing::{FixtureSource,FixtureSourceBirth};
    use semio_framework_value_native_clone_engine::{CloneBacking,allocate_clone_storage};
    use semio_framework_value_clone_selection::{ArrayPrefixShape,ArrayPrefixSelection,select_array_prefix};
    #[path = "../../../🧮️scalar/🧪️tests/🦀️.rs"]
    mod scalar_authority_tests;
}
#[path = "."]
mod w_retained_clone_native_collections_tests {
    pub use semio_framework_value_retained_clone::retained_clone::native_collections::*;
    #[path = "../../../🧺️std-collections/🧪️tests/🦀️.rs"]
    mod tests;
}
#[path = "."]
mod w_retained_clone_dynamic_private_binding_tests {
    pub use semio_framework_value_retained_clone::retained_clone::dynamic::*;
    #[path = "../../../🌱️dynamic/🧪️tests/private.rs"]
    mod private_binding_tests;
}
#[path = "."]
mod w_retained_clone_dynamic_selected_close_tests {
    pub use semio_framework_value_retained_clone::retained_clone::dynamic::*;
    #[path = "../../../🌱️dynamic/🧪️tests/🎯️dispatch/🦀️.rs"]
    mod selected_close_tests;
}
#[path = "."]
mod w_retained_clone_native_collections_selected_close_tests {
    pub use semio_framework_value_retained_clone::retained_clone::native_collections::*;
    #[path = "../../../🧺️std-collections/🧪️tests/🎯️dispatch/🦀️.rs"]
    mod selected_close_tests;
}
