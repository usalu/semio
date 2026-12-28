//! 🥧️ Companion test crate `os-store-durable-group-tests`: the durable owned-group journal, recovery and tool transaction laws of the Store.
//!
//! 🧭️ The tests use the public API of the Store crates only; the shared demo document, the mutation fixtures and the store prelude come from the fixtures crate.
#![cfg(test)]
#![allow(unused_imports, dead_code, ambiguous_glob_reexports, async_fn_in_trait, clippy::all)]


use semio_os_store_testing_prelude::*;
use semio_os_store_testing_fixtures::*;
use semio_os_store_testing_doubles::*;
use semio_os_store_testing_doubles::store::ArtifactStore;
use semio_os_store_testing_fixtures::demo::{AddN, AssignN, DeleteN, DemoMutation, SetN};
use semio_os_store_testing_fixtures::lossy::{LossyMutation, SetN as LossySetN};
use semio_os_store_testing_fixtures::severity::{SetErrorN, SetFatalN, SetN as SeveritySetN, SetWarningN, SeverityMutation};
use semio_os_store_testing_fixtures::timestamped::{SetN as TimestampedSetN, TimestampedMutation};
use semio_os_store_testing_fixtures::validated::{AssignN as ValidatedAssignN, SetN as ValidatedSetN, ValidatedMutation};
use pack::snapshot::ArtifactSqliteSnapshot as _;
use semio_os_store_snapshot_clone::RetainedCloneEdit;
use semio_os_store_snapshot_clone::RetainedCloneEditCursor;
use semio_os_store_snapshot_clone::RetainedCloneEditStep;
use semio_os_store_snapshot_clone::RetainedClonePreparationFactory;
use semio_framework_value::retained_clone::{RetainedCloneGrant, RetainedCloneProgress, RetainedCloneRef};
use semio_framework_pack_json_retained_schema::testing::{OWNED_SCHEMA_TEST_FIELDS, owned_schema_test_cursor, drive_owned_schema, schema_test_close_grant};
use semio_framework_value::testing::physical_test_close_grant;

#[path = "../🔬️unit/🦀️.rs"]
mod durable_group_tests;
#[path = "../../../🌳️graph/🤝️group/🧪️tests/🦀️.rs"]
mod composition_group_tests;
#[path = "../../../../🧪️tests/📤️outbound-announcement/🦀️.rs"]
mod outbound_announcement_tests;
#[path = "../../../../🧪️tests/🧪️published-reload/🦀️.rs"]
mod published_reload_tests;
#[path = "../../../../🧪️tests/🚧️history-room/🦀️.rs"]
mod history_room_tests;
#[path = "../../../../🧪️tests/📮️bound-transaction/🦀️.rs"]
mod bound_transaction_tests;
#[path = "../../../../🧪️tests/🧪️deferred-reprojection/🦀️.rs"]
mod deferred_reprojection_tests;
