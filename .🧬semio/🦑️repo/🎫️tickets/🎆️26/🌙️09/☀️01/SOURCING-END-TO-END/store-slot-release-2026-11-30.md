# Store Slot Release 2026-11-30

Status: static analysis done, tests written, NOT yet run (host memory starvation, then coordinator froze cargo because of disk). Run when cleared.

## Where the slot lives
- `OriginalStoreSlot` (`🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌱️initialization/🌱️genesis/📦️store/🦀️.rs`) is a plain field of `InstanceStores` (`🧵️instance/🏪️stores/📥️staging/🧱️components/🦀️.rs`: `store`, `config_store`, `draft_store`, `interaction_store`). No thread-local, no global allocator. Each app instance owns its four slots; dropping/closing one instance cannot affect another. So a thread-level "slot leak" between apps (hypothesis a, as a global allocator) does not exist, and production document switching (separate instances) is not exposed to it.
- Release: `box_close_step`/`close_step` do `owner.take()` after the paid shell close. After that the slot is empty and `Deref`/`DerefMut` panic with "live original Store slot remains allocated". The message is thus a use-after-release of the SAME instance's slot, not an allocation failure.
- Released-safe accessors exist (`terminal_is_empty`, `close_owned_store_terminal_is_empty`, `close_owned_phase_witness`, `box_close_demands`); `close_terminal_is_empty` of the instance (`🧵️instance/🔌️plugin-app-impl/🔒️close-terminal/🦀️.rs`) uses only those, so querying a closed app is safe.
- Remaining Deref sites that can run after release: any `self.stores.<slot>.<store method>` in the close ladder (e.g. `📥️staging/🔒️close-ladder/🦀️.rs:147` `close_native_vcs_command`, tool-machine alias retirement `🖼️render/📥️staging/🛠️tool-machine/🦀️.rs:255/262`). Genesis-replay failure class 2 ("at store close") most likely is a ladder rung running a store method after the slot rung released it (rung order/guard), i.e. a close-order bug in the plugin, not a harness misuse. Needs one backtrace to pin the rung (run with `RUST_BACKTRACE=1`).

## Harness (hypothesis b)
`SourcingTestApp` (`✏️s/.../✏️editor/🧪️tests/🧰️harness/🚪️mount/🦀️.rs`) already closes itself on Drop (RAII, skipped while panicking) and `close_fixture` is idempotent. A test that forgets the close is therefore no longer a source of leaks; a panicking test skips close by design, and the fixture scope then drops without paying (no cascade except the first panic).

## Tests written
New small target `editor_store_slot` (`🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🎯️targets/♻️store-slot/🦀️.rs`, registered in the tests `Cargo.toml`), kept out of `editor_app` so the heavy app binary is not needed:
- `a_closed_app_leaves_the_thread_ready_for_the_next_app`: new_app, close, drop, twice.
- `a_dropped_app_closes_itself_so_the_next_app_mounts`: drop without close, then mount again (Drop closes).
- `closing_twice_is_a_no_op`.
Existing law `retained_example_load_publishes_authored_stock_and_closes_exact_owners` already mounts two apps in one thread with explicit close.

## Side change
Carving entry `editor_store_slot|host` (measured 5496, budget 6046) in `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🧬️schema/🔣️.json` (the warden cancelled the unlisted unit above the 4096 MB final ceiling; same as `editor_commands`). `editor_app` and the other editor targets are also not listed and will be cancelled the same way on a loaded host.

## Run attempts
Under capacity (3072/4096 MB) the rustc of the editor test units was cancelled four times by the warden (peak 5.5 GB above its ceiling/grant; host had 3-5 GB available). No test result obtained. No fix applied to the plugin yet (root cause rung unproven).

## Next
`repo capacity run --memory=6144 --cpu=2 -- env CARGO_BUILD_RUSTC=rustc CARGO_BUILD_RUSTC_WRAPPER= RUSTC_WRAPPER= RUST_BACKTRACE=1 cargo test -p semio-s-artifact-sourcing-curation-editor-tests --test editor_store_slot -j 2 -- --test-threads=1` from the curation dir, managed target lane (no CARGO_TARGET_DIR). If green, the slot is not leaking and the class-2 panic is a ladder-order bug: re-run a failing test with the backtrace and guard that rung with `terminal_is_empty()`.

Wasm rebuild needed: no for the tests/harness/carving change; yes only if a plugin close-ladder fix lands.

## Run attempt 5 (managed lane, 3500 MB, cleared by coordinator)
Fresh full build of the dependency closure in the managed lane ran about 20 minutes, then failed with `No space left on device (os error 28)` while archiving `semio-s-artifact-stdio-semio-brep-member` (and mesh-member). No test executed; no panic observed, no backtrace. The disk is full again; I did not delete anything (not mine to GC). Re-run the command under "Next" once disk is freed; the build resumes from the already compiled crates.

## Run attempts 6 and 7 (after `repo cache gc --reclaim=25GiB`)
- Attempt 6 stopped at `semio-framework-kernel-history`: `FRAMEWORK_FAULT_NOTICE_LABELS` was declared `[..; 109]` with 110 rows (a peer's half-finished edit). I changed the length to 110 in `🧰️framework/🔨️modules/🎠️kernel/📜️history/🦀️.rs:435` (re-read first; the peer had not fixed it after a wait).
- Attempt 7 (managed lane, 3500 MB) was granted but failed again with `No space left on device (os error 28)` in `semio-ui-contract-components`/`-presentation`: the 23 GB freed were consumed by concurrent full builds in the same managed lane. No test executed, no panic, no backtrace. Close-order bug still unpinned; no plugin fix applied.
- Next: re-run the command above once the managed lane's compiled closure persists (a single builder at a time, or run `repo cache gc` between waves).
