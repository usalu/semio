# Layout Plugin End to End: Status 2026-12-15 21:15

## 1. Goal criteria status

- Acceptance probe: 11/11 passed at 15:15 on port 52076.
- TS suite `@semio-tech/layout-js:test`: exit 0. Run 9 executed 104 pass, 0 fail. Run 11 was a cache replay.
  - Check: `GRAPH-SERVICE-STALL-20261215.md` records run 9 (`20261215T143434782Z-5540-jwxtfx`) as exit 1, because the separate `layout:typescript:strict` step failed on four errors outside Layout. Confirm that the exit 0 comes from a rerun or a changed step before closing.
- Cargo check of the Layout workspace: still failing because of the 16:40 stale-write fallout, which an agent is restoring.
- Dev server: currently down. It was killed twice by the memory warden and once by a cache-store identity change.

## 2. Fixes made today

- Escape clears the selection with a docked panel open: `engine/elements/ShellHost/panel-exclusivity/index.ts`, `engine/elements/ShellHost/shell-core-state/index.ts` (`LAYOUT-SELECTION-EXPORT-20261215.md`).
- Plain tree click replaces the selection: `engine/elements/Interpreter/node-tree/index.tsx`, `engine/elements/Interpreter/tree-windows/index.ts`, `engine/elements/Interpreter/element-host-registry/index.ts` (`LAYOUT-SELECTION-EXPORT-20261215.md`).
- PNG export listed as a cancellable task: `engine/elements/ShellHost/operation-settle/tasks/index.ts`, `engine/elements/ShellHost/shell-actions/input-funnel/program-dispatch/index.ts` (`LAYOUT-SELECTION-EXPORT-20261215.md`).
- PNG encoder skips non-covering shapes in one step (Rust, needs component rebuild): `layout/.../engine/export/validate-plan-and-svg/rs` (`LAYOUT-SELECTION-EXPORT-20261215.md`).
- Lane image no longer reads lsof status 1 as "held": `🍎️image/🔁️detach/🟦️.ts`, `unit-cache/🧵️lane/🏊️pool/🧩️image/🟦️.ts` (`LANE-IMAGE-BUSY-RESIZE-20261215.md`).
- Wasm admission tempfail is rerun: `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🕸️wasm-build/🟦️.ts` (`SURFACE-RS-TEMPFAIL-RERUN-20261215.md`).
- Layout windows leave the pending node: `🧱️built-node-stores/🟦️.ts`, `🔁️contributions-refresh/🟦️.ts` (`LAYOUT-WINDOWS-PENDING-20261215.md`).
- Activation mismatch removed: `🔌️PluginRuntime/🚚️handle-turn-drive/🟦️.ts`, `🎯️targets/🧊️wgpu/🐚️plugin-bridge/🔌️plugin-module-loader/🖼️render-and-turn-drivers/🟦️.ts` (`LAYOUT-ACTIVATION-ACCEPTANCE-20261215.md`).
- Local-first autosave without a gesture: `ShellHost/📎️local-folders/🟦️.tsx`, `ShellHost/🗄️shell-uri-documents/🟠️close-document/🟦️.ts` (`LAYOUT-RELOAD-PERSISTENCE-20261215.md`).
- Sealed graph service runs the client's seal: `build/.../🏡️resident/🏗️composition/🌐️host/🟨️.mjs`, `build/.../🏛️sealed/🚦️trampoline/🟦️.ts`, `build/.../⌨️command/🌐️host/🟦️.ts` (`GRAPH-SERVICE-STALL-20261215.md`).
- Memory-pressure cut gets its own decision and real numbers: `build/🏡️resident/🏗️composition/🌐️host/👷️slice-pool/🟨️.mjs`, `🧬️schema/🔣️.json` (`GRAPH-SLICE-ZERO-CEILING-20261215.md`).
- Orphan unfunded child is recognised from the structured refusal: `🏗️native-build/💾️storage/🧹️cleanup/🎛️command/🟦️.ts` (`GRAPH-SERVICE-STALL-20261215.md`).
- Reinstall compile error fixed (missing `Q` trait import): `…/🩺️doctor/🔎️probes/📈️change-rate/🦀️.rs` (`REPO-REINSTALL-STUCK-20261215.md`).
- Stale-write losses restored and `HostCancel` set to lane 18: `📬️typed-operation/🦀️.rs`, `🧫️fixtures/🔣️.json`, `document-original` files (`DOCUMENT-ORIGINAL-STALE-WRITE-20261215.md`).

## 3. Root causes

- The 16:40 stale write of 101 files: a peer wrote from a stale tree between 16:40:25 and 16:41:20. Untouched consumers still reference the removed symbols. Pre-write copies are in `.cache/f/lost`. The restore is partial: the TS host-receipt runtime has no copy, so four host tests cannot pass yet (`DOCUMENT-ORIGINAL-STALE-WRITE-20261215.md`).
- `fseventsd` holding 12 GB of swap, with the host at its swap ceiling.
- The `node_modules` symlink dangling after cache gc.
- The `repo` reinstall taking about 50 min because the registry (`🧰️framework/🔨️modules/🏃️process/🧰️tools/🔣️.json`) is `include_str!`'d into `semio-framework-tool-registry`, so about 550 crates recompile (`REPO-REINSTALL-STUCK-20261215.md`).
- The misleading "0 MB" slice text: the pool treated `memory-pressure` like `memory-budget`, so it printed empty `kind` and `limit` 0. The host was short of memory, not over a ceiling (`GRAPH-SLICE-ZERO-CEILING-20261215.md`).
- Workspace membership drift from stale writes by machines `server` and `m12`.

## 4. Open items

- Restart the dev server. Rust changes (PNG encoder, lane and tempfail code) need a component rebuild (`repo run @semio-tech/framework-os-dev:activate-layout-react-prototype`) before a restart. Then re-time `claude-layout-png-trace.mjs`, since the 4096-sample change was never measured.
- Confirm the Rust test `png_row_skip_keeps_bytes_and_drops_steps` (not yet confirmed; the step-count bound is not asserted).
- Finish the Cargo re-check of the Layout workspace after the restore.
- Confirm the TS suite exit code (see section 1).
- Rebuild the TS host-receipt runtime (`hostCancellationAdmissions`, `registerHostCancellation`, `adoptHostDocumentEffect`, `acknowledgeHostDocumentOutcome`, `wgpuCancellationAdmissions`) so the four host tests can pass.
- Re-check edits made after 13:48 in `build/🧪️tests` (restored from snapshot `repo-4`) with their authors.
- Escape in the wgpu shell still uses its own Rust routing (`Shell/targets/wgpu`).
- Follow-ups (not blocking the symptom): why the presence ledger loses keys between turns, and the sticky `vortex` mirror.
- Known framework bugs:
  - fleet offload returns 401 without credentials;
  - `repo doctor` reports healthy while builds wait for lane disk;
  - `relink-dependencies` misjoins paths into `Users/…`;
  - the headless-shell sync-IPC stall;
  - the capacity ledger counts reclaimable cache as held;
  - the `🌐️host` test expects `repo cache cas gc` wording.
- Close-out: delete `🗑️generated/` (1.7 GiB) and the four tool logs; decide on the about 1 070 ambiguous JSON files; then `ticket_close`.

## 5. Clean long-term improvements

1. Replica optimistic concurrency per file: reject writes whose base hash is stale, and surface the conflict instead of parking the loser in `.cache/f/lost`.
2. Reverse-dependency checks at write time: a daemon type-checks and `cargo check`s the crates a changed file reaches, so breakage shows in seconds.
3. Load the tool registry at runtime or per build, not through `include_str!`, so a registry change does not recompile about 550 crates.
4. Let a heal or flight holder carry its own environment, and bound fleet-claim waits, so waits do not serialise at 10 min per output.
5. Capacity accounting that counts inactive and purgeable memory as reclaimable, matching the OS.
6. Sealed runs admitted against a snapshot-independent seal, so a long capacity wait cannot invalidate the run.
7. Typed errors and leases shared by TS and Rust across process boundaries, with no prose matching (problems 8, 9, 12 and the storage orphan).
8. One-command acceptance per plugin: a `repo` target on the repo browser path, run against a warm dev server, with selectors kept in the schema as stable `data-testid`s.

### Typed operation fault import

The run10 Wasm compile reported that `ArtifactBoundedToolFault` was no longer exported through `semio_plugin_decl_app::tool_contract`. Updated `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/🧾️typed-operations/📥️staging/📬️publication/📬️typed-operation-unit/🦀️.rs` to import the actual `semio_plugin_decl_tool_records` owner. The typed-operations manifest already declares that dependency; its child-group sibling uses the same direct import. The other tool-contract imports in the crate refer to currently present module types. This is a static source/dependency check; no build was started.

The same unit's `completion_fault::borrowed_report` call also now uses the tool-records crate, which publicly mounts that module. Reconciled the independently declared tool-records edge in 141 Cargo locks (including root and Hub) whose existing package identity and direct dependency records were present. Another 38 locks containing typed-operations did not have a unique existing tool-records package record and were left for a scoped lock refresh. No Cargo build was run.

Follow-up: all 38 locks previously missing the tool-records owner, including the Layout bridge, had each of the canonical record's nine direct dependencies uniquely present. Inserted the exact root record and only edges supported by existing unique live consumer manifests: 19 in Layout bridge and 705 across the other 37 locks. Bun's TOML parser verified the Layout bridge lock and its typed-operations edge. This establishes that specific package closure only; unrelated lock drift was not assessed. No Cargo build or download was run.

Retirement ownership drift was corrected in the two job context files and the receiving test, and the step manifest now directly names the standalone retirement crate. Root, Hub, and framework locks were reconciled against unique live manifest edges; TOML parsing verified the retirement package and step edge. The distinct cache-GC `🔒️in-use` package was absent and unreferenced, so its root member and lock record were removed. The cache-status task package, in contrast, is present and referenced and was preserved. A concurrently lost Hub typed-operations edge was restored and directly verified. No build was run.

Run11 linker repair: restored `withRepositoryCommandLeaseScopeV1` in the storage opening owner. It validates the original invocation and checkout, opens and holds the lease partition or reuses the ambient command owner, validates the physical directory, and closes owned storage with failure preservation. Pinned Bun dynamically imported the playground module and found `playgroundGeneratedArgumentsV1` from the repository cwd. The focused lease-admission suite had three open cases pass and three pending-fence cases fail early because the test's invocation lacks the captured runtime entry provider; an isolated pending test reproduced the same error. Pending-fence behavior is therefore not verified by that suite.

Pending-fence harness now uses its existing production captured-runtime provider and births the real lease partition before applying the fence, instead of creating an unformatted fake directory. The isolated pending case then reaches compiler-capacity queuing despite the active fence. The fixed-storage namespace guard only runs when `leaseNamespaceFence: true`, which the production lease-partition opener currently omits. This distinct production issue was reported for coordination; no guard change has yet been made.

The lease opener now passes `leaseNamespaceFence: true` only for the actual lease partition, activating the existing fixed-storage guard. The adjacent test uses the real runtime provider and genuine partition birth, and accepts the expected retained refusal only after its assertions and cleanup. The focused pending cases passed 3/3 with nine assertions; the full lease-admission suite passed 6/6 with 21 assertions.

After run12 captured its source, concurrent root-lock drift removed the standalone retirement record and two direct edges. Restored the exact Hub retirement record after checking its nine uniquely present dependencies, plus manifest-backed step-to-retirement and typed-ops-to-tool-records edges. Pinned Bun TOML parsing verified all three requirements. No build was run.

Before the next capture, restored the missing retirement manifest from the retained `65dc542029ee` cut, its step-manifest edge, the root and Hub retirement records and step/typed-operation edges, and removed the absent in-use package's root member and unreferenced lock record. Pinned Bun TOML parsing verified the two lock closures and manifest name. No build was run.

Run18's replication facade failed because its two existing `original` reexports named a module not mounted by the frames crate. Restored the public `🧬️original/🦀️.rs` module mount in `🧰️framework/🔨️modules/📡️replication/📡️wire/🦀️.rs`; that source owns the bounded original client/server and upload JSON protocol. Its only external dependency, pack-json, was already declared by the frames manifest and present in root, Hub and framework lock edges. No build was run.
