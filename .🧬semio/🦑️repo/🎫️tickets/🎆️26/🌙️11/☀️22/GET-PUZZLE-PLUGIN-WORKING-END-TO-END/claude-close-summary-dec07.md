# Ticket Close Summary (2026-12-07 23:00 CET)

## End-to-end state

| Check | Result |
| --- | --- |
| WASIp2 component (22:36 build, layers 2, 2b and 2c) | 20/20 actor invocations; descriptor Pack and JSON match ([details](claude-final-verify-dec07.md)) |
| Browser core (19:50 build, layers 2, 2b and 2c) | Bindings, production catalog, Vite bundle (board, puzzle-2d/3d/5d) and four Board sessions in Node all verified |
| Painted board | Both 2D examples project and validate against the Board snapshot schema (1/0 and 180/179 nodes/edges) |
| Close stall | `step:no-items` turns drop from 18 to 1, and the remaining one is the normal per-turn limit ([details](claude-close-items-slice-dec07.md)) |
| fem2d crate split (source boundary) | `semio-s-artifact-fem-2d-editor` 23/23 ([details](claude-fem2d-boundary-dec07.md)) |
| Native tests for the close fixes | stock 8/8, original-core-budget 8/8, original-native-progress 17/17 |

## Changes today

- **Layer 2:** a tool job's unspent credit narrows at close (`narrow_credit`, `narrow_original_credit`, `ErasedToolJob::close_step`).
- **Layer 2b:** an idle decoder scope narrows at close (`narrow_scope`, `narrow_original_scope`).
- **Layer 2c:** the zero-item step gate first returns idle decoder items to the Source stock (`StepContext::relieve_original_stock`, used by `try_step_on_original_caller`).
- **Diagnostics:** a retained-axes and hold breakdown at silent gates (`retained_axes_text`, `hold_text`).
- **fem2d:** the result commands are split into their own crate so the editor stays inside the Rust source boundary. Locks and build owners are synced.

## Open, outside this ticket

- `admission::tests::settled_construction_admits_exactly_its_turn_quote_and_refuses_one_below_without_state_change` fails because of another session's logical-clock fixture change ([triage](claude-action-bus-admission-test-dec07.md)).
- The registry descriptor test needs the native launcher. Building it is blocked by another session's unfinished graph-producer `targets` move ([details](claude-build-caller-required-dec07.md)).
- The post-build live-tree audit refuses finished multi-hour builds when other sessions edit audited files (30 and 44 files today). Snapshot-stamped builds are the clean fix ([recommendations](claude-status-and-speedups-dec06-pm.md)).
- Waiting on the user's decision:
  - activation runs for 2D/3D/5D;
  - deleting `🧪️tests/🎟️loader-bound/`;
  - promoting the sealed snapshot;
  - installing the launcher.
- Native macOS and Windows cannot be verified on this Linux host.

## Files

The list of changed files is in [claude-ticket-files-dec07.md](claude-ticket-files-dec07.md), plus the layer 2/2b/2c, fem2d and lock files listed in this ticket's close call.

## Dec 8: Puzzle keys follow the list-delta `Ord` bound

Another session made `KeyOf::Key` require `Ord` (`🪡️list-delta/🦀️.rs`, 03:17). The snapshot WASIp2 build then failed on `Puzzle3dKindCompatibilityKey`. All three Puzzle compatibility keys (2D, 3D, 5D, in `🧬️schema/🔺️diff/🦀️.rs`) now derive `PartialOrd, Ord`. No other key type in the Puzzle closure needs it: they are `String`, tuples or framework types that are already `Ord`. Non-Puzzle keys are left to that change's owner: BIM `ModelNode`, energy `EntityId`, and the ui transaction test.

## Dec 8: snapshot WASIp2 build verified end to end

- **Build:** the WASIp2 component linked at 07:33 from the source snapshot (then still at `🗑️generated/snapshot-wasip2`), including the Ord key fix.
- **Snapshot proof:** all 11382 Cargo closure sources match the snapshot blobs ([audit](claude-snapshot-stamped-audit-dec07.md)).
- **Scenarios:** 20/20 actor invocations passed. That is editor and viewer for 2D, 3D and 5D in en and de, plus the constrained, file-picker, import-cancel, renderer, translation and checkpoint scenarios.
- **Descriptor:** the Pack and JSON match the committed descriptor (6 apps, 288805 canonical bytes). Component SHA-256 `1f4e6f84…0e914a`.
- **Path length:** snapshots moved from the ticket folder to `.cache/s/<lane>` via `snapshot_base`. Under the ticket path, mirrored sources exceeded the 256-character contract, and `repo tools exec` refused the browser lane.
- **`repo cargo`:** the installed `repo` refuses every call since another session edited the Cargo request contract at 06:59 (the binary's embedded contract differs). Native tests now run through `claude-native-tests.sh`: the pinned toolchain under `repo capacity run`.

## Dec 8 morning: tests

- **Action-bus admission:** 36/36 (`--lib`), fixed in the test only.
  - The fixture's `turn_with_decoder` pays the origin refresh outside the callback's grant, so the full turn quote was only an upper bound there.
  - The test now drives `refreshed_turn_with_decoder` with the business quote. It asserts `refreshed(business) == original_construction_settled_turn_quote`.
  - The exact quote settles. Items-1 and copy-bytes-1 refuse with no state change and no heap effect.
  - Details: [triage](claude-action-bus-admission-test-dec07.md).
- **Capacity ledger lock race:** physical lock 2/2, capacity ledger 32/32, live Rust/TS writer exclusion 3/3 ([report](claude-capacity-ledger-lock-race-dec08.md)).
  - Also fixed: the host-dependent `bad-format` roster case. Its owner liveness is now explicit, with a new `bad-format-ended` case.
- **Registry descriptor test:** blocked again, this time by another session's debug tracing (07:47).
  - It writes to `/Users/ueli/Documents/semio/...trace.log` in 8 `repo` files, which crashes `repo` cache-partition opening on every Linux host.
  - Left alone because that session was mid-investigation. It was removed by about 09:20, and the test reran.
- **Root `rust-toolchain.toml` restored (08:07).**
  - It was deleted from the live tree between 07:46 and 08:02, with no relocation.
  - The taxonomy still declares `root-rust-toolchain` at that path, and no other pin exists.
  - Every rustup-based `cargo` call on every host then failed with "rustup could not choose a version". That included `repo`'s pre-graph manifest check, so the registry test failed again.
  - Rewritten with the committed content. `cargo --version` resolves `nightly-2026-07-20` again.
- **Inodes (11:30).**
  - The registry test's dependency fleet install was refused: 82511 inodes free, 86261 needed. `/home` was at 99% of 5.97M inodes, with 158 GB of space still free.
  - I removed my verified WASIp2 build lane and guest scratch, then ran `repo clean`. Free inodes rose to 449k.
  - `repo clean` itself crashed afterwards with "Original parent Script process invocation required" (`🏃️process/🧭️routing/📥️invocation`), apparently another session's process-routing change. It still removed data first.
  - My browser snapshot at `.cache/s/pb` holds about 475k entries while its build runs. It is deleted when the ticket closes.
- **Registry descriptor test: 23/23.**
  - **Blocked through `repo test-file`.** The generate prerequisite needs `framework-actor-rs:typegen`, whose `repo cargo test` is refused by both binaries:
    - the installed `repo` (Dec 7 19:20) has a stale Cargo request contract;
    - the native CLI rebuilt at 11:37 reads a capacity-policy x-contract that other sessions changed since.
    - Both refusals ask for `repo run repo-mcp:install`, which is the user's decision.
  - **Run directly instead:** the test file itself does not read generated output, so I ran it with `repo tools exec --light bun -- test`.
  - **Root cause of its 6 failures:** stale fixtures. Since Nov 27 the schema requires `manifest.label` to be a `RegistryLocalizedLabel` (`native`/`reuse` × `en`/`de`), but the fixtures (Nov 5) still used plain strings.
  - **Fix:** the fixtures were hand-upgraded (15 labels). All 6 valid cases now validate. Each of the 12 invalid cases fails only for its intended reason, checked against Ajv with `allErrors`.
- **Browser snapshot rebuild stopped for inodes** ([details](claude-snapshot-stamped-audit-dec07.md)). The browser side remains verified by the Dec 7 19:50 build.
