# Native Fixture Ownership Audit — December 16

The inline reservation regression lives in `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧪️tests/🔬️plugin-runtime-plugin-builder-contract-part-4/🖱️interaction-hover-and-select-laws/🦀️.rs`, included by its part-4 root and mounted under `plugin_builder_contract_tests_4` by the declared `semio-plugin-tests-14-2` library. Its sibling `🔣️inline-reservation.json` exists at the `include_str!` resolution site; the relevant absolute paths are below 256 bytes. The JSON requests 70 hover interactions, zero retained reservations after each, and a real `noteShellCommand` with `shell.windowActivate`. The reserved action helper exercises fixture admission and registered typed-operation settlement; the note route requires `commandId` and permits omitted label/detail. The fixture checks live slots, cancellation count, pending queues and indices before paid close. The smallest discovered exact route is:

```sh
repo test-rust semio_plugin_tests_14_2::plugin_builder_contract_tests_4::inline_interactions_release_reservations_before_next_shell_note
```

The close fixture is in `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/🏁️close-maintenance/🔒️close-ladder/close-owner.test.rs`; its adjacent `close-owner.csv` exists and the production close-ladder module mounts it under `#[cfg(test)]`. The owning manifest declares `semio-plugin-instance-close-maintenance` with library root `../../🦀️.rs`, which declares `close_ladder`. The smallest discovered exact route is:

```sh
repo test-rust semio_plugin_instance_close_maintenance::close_ladder::close_owner_test::typed_owner_precedes_its_dependencies
```

The CSV has 14 rows covering earlier and dependent rungs with pending true and false, and the test compares them against the actual `typed_owner_precedes` predicate. This is a useful native predicate test but does **not** construct a mounted instance, own a live emission/typed frontier, or run the paid close ladder. Therefore it cannot by itself prove the original real-owner UnsupportedOwner failure is repaired; a real mounted close regression or the qualified role-switch browser check remains necessary. The neutral SQLite oracle passed previously. Inspection found no missing `include_str!` files or obvious visibility mismatch, but neither Rust test has been compiled or run in this audit, so build success and runtime behavior are unproven.
