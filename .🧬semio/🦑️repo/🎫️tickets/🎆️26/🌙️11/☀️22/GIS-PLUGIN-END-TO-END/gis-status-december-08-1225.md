# GIS Status on December 8 at 12:25 CET

## Progress

The signed release Hub on a fresh cut has compiled 1,020 of about 2,149 units, with 3 Cargo jobs, local compilation only, and no errors. This run includes every fix so far. The Hub binary has already compiled and linked twice with the current settings: once on Dec 7 at 19:07 and once on Dec 8 at 02:56.

Everything after the link is still unproven end to end: retained font and component preparation, the trusted catalog publication, Hub readiness, the s shell, and the three browser acceptance stages. Since 03:45 those stages have been fixed to work from the cut, but no run has reached them yet.

## Time to Finish

- The remaining roughly 1,130 units take about 3–4 h; the heavy Stdio and IFC members compile serially at 5–10 GB each.
- The post-build stages, Hub, s shell and browser acceptance take another 1–2 h.

Earliest end to end: about 16:00–18:00 CET. That holds only if peers stop breaking the live tree. Every relaunch this morning came from peer edits, not from the GIS code.

## Problems Since 02:25 and Their Fixes

| # | Problem | Fix |
|---|---|---|
| 18 | `os_hub` link held for memory (needed 7 GB plus a 2.5 GB margin) | Admitted automatically after about 10 min; the binary links |
| 19 | Retained font preparation compared the cut lock with the live lock, which drifted at 16:27 | Font preparation runs in the cut's private overlay (worker) |
| 20 | The same live comparison in retained component preparation, the GIS cold-map laws and compiler packet reads | Everything after the build reads the cut (two workers in parallel; a Haiku audit found the sites) |
| 21 | The overlay reused the playground capture, which compares live root entries with the cut | Borrow-only overlay path for Hub cuts |
| 22 | Snapshot base moved from `~/.l/3f08/c` to `~/.lv/o/3f08/c`, which orphaned held cuts | `checkoutSnapshotBaseOfV1` |
| 23 | **Mass deletion at 08:06**: source files across `✏️s` removed (dev catalog, avi and idml crates, spatial kernel, note, space, sourcing and others). It broke the Hub import, every Cargo plan, and every promotion | Restored 16,530 files from the 02:57 snapshot lane plus 113 crate manifests, overwriting nothing. See [mass-deletion-2026-12-08.md](mass-deletion-2026-12-08.md) |
| 24 | Peer syntax error in `🧩️driver-stages/🟦️.ts` | Minimal fix |
| 25 | The `Mutations` derive (changed by a peer at 09:54) found no repository root in the fleet offload sandbox | `SEMIO_OFFLOAD=never`; the crate compiles locally |
| 26 | `repo cargo` refuses the old launcher ("native repo binary only") | Scripts switched to the installed launcher 1.1.0 |
| 27 | The lane was reclaimed between runs, forcing a full recompile | The loop holds and reuses its cut after tooling failures; gc keeps disk around 20–30 GiB |

## Anticipated Risks

- More peer breakage in the live tree (deletions, half-landed refactors, syntax errors). Each costs a fresh cut and hours of compiling.
- The post-build stages have never completed in a real run.
- Disk at 21 GiB, around the soft watermark: reclaim could evict the lane again.

## Resource Use

- **CPU:** load is about 6–8 of 10 cores with 3 Cargo jobs. Heavy units run alone by memory admission.
- **Memory:** 43% free. Memory is the limit: the per-run broker budget and the single-crate peaks of 5–10 GB.
- **Agents:** 3 Sonnet workers fixed retained-cut defects in parallel with the build, and 1 Haiku audit found the next failure sites before a run reached them. Agents do only work that needs no compiler.
- **Fleet:** offload is disabled for this run because the sandbox lacks the repository-root markers. That costs remote capacity but removes a failure mode.

## Long-Term Speed Improvements

These add to the December 7 and 08:00 reports.

1. **Protect the shared tree from mass deletions:** the replica daemon should refuse, or quarantine for review, any change that deletes more than N tracked files in one burst without a ticket reference. It should also keep a rolling 24 h content-addressed trash so restoring is one command. Today the 02:57 snapshot lane was the only backup.
2. **Atomic multi-file refactors:** land a move together with its consumer updates (the catalog move without the Hub import, the avi move without the workspace members). A pre-landing check could compile the affected crates and resolve the affected TS imports.
3. **Offload sandbox parity:** the fleet input root must include everything a proc macro may read, such as the root markers, or the derive must anchor on a marker the input root always contains. A parity test should run each proc-macro crate both locally and offloaded.
4. **Durable unit cache:** restore from the content-addressed unit store, not from the lane's target directory, so a reclaimed lane never forces a 4–6 h recompile.
5. **A first-class signed GIS acceptance operation:** it should own cut capture, holding and reuse, the deadline class, the jobs grant, and the post-build stages. It would replace this ticket's shell drivers (`relaunch-signed-loop.sh`, `wait-catalog-then-relaunch.sh`).
6. **Post-build dry run before the long compile:** run font, component, catalog and broker preparation against the cut with an empty binary before compiling. Failures 19–22 would then appear in minutes, not after 5 h.
- 16:45 CET: the Hub linked again on cut ecff845e5142, and retained preparation ran inside the cut overlay. It then failed in `requirePinnedWorkspaceBindingsV1` with `ENOENT 🌎️hub/node_modules/@types/react-dom`: react, react-dom, @types/react and @types/react-dom pointed into dependency generation 2c23afc92a688f2c9dcf, which had been reclaimed while still linked, a dependency GC defect. `repo dependencies sync --scope 🌎️hub` relinked `🌎️hub/node_modules` to 0a6b743286a9c2d39f96, with no dangling links left. The loop is rerunning on the same cut.
- 17:40 CET: `semio_s_artifact_stdio_binary_editor` (about 9.8 GB forecast with `codegen-units=1`) waited more than 20 min for admission; the host never has about 13 GB free. Added 8-unit overrides for stdio binary-editor, binary-io-registry and semio-presentation-member (profile tests pass 23 of 23), promoted, and relaunched on cut ecff845e5142. Also, the dependency-generation GC now keeps providers that kept generations link into, and `ensure` repairs scoped dangling links. See [dependency-generation-gc.md](dependency-generation-gc.md).
- 17:50 CET: the retained cut ecff845e5142 can no longer run. A peer is adding `retryable` to the admission protocol (schema and Rust, 17:30), and the live tooling now computes protocol `85301744de4f`, while the cut and `Cargo.toml` declare `6f8f88204fd0` (`running-broker-protocol-differs-from-selected-compiler`). I also sorted the ui-contract `inputPatterns` in `🔣️taxonomy.json`, a peer edit at 17:15 that broke taxonomy validation. Waiting for the protocol change to become coherent, then a fresh cut.
- 18:00 CET: the peer's `retryable` admission change was left half-done for over 10 minutes, with the schema and Rust updated but not the declared protocol. I set `protocol` in `🎟️admission/📦️packages/🦀️rust/Cargo.toml` to the computed `85301744de4f…`, and started a fresh-cut signed run (local, 3 jobs).
- 04:15 CET on December 9: the build stalled at 1,967 units. Five compiler wrappers waited for admission while the broker counted a 4,281 MB running unit (`xlsx_base`) that had no process: a leaked broker grant, a scheduler bug. Restarted on cut 6df86a5d278c to restore from the held lane. Disk sits at 14–17 GiB because peers keep creating Rust lanes; idle ones were removed.
