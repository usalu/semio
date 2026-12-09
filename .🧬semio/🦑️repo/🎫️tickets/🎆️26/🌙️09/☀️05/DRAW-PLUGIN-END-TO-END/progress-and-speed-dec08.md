# Draw End to End: Progress and Development Speed (2026-12-08, 02:45)

## Where it stands

Draw does **not** work end to end yet, and nothing has been verified in the browser.

| Done-criterion | State |
| --- | --- |
| Crate checks natively and for wasm32-wasip2, and its tests pass | Not run on current source. The first attempt (`repo cargo test`) was stopped to free memory for the activation. |
| The descriptor pair is accepted | Not run. It is part of the activation chain (`os-plugin-describe-rs`, `semio-hub-draw-component:component`). |
| `@semio-tech/draw-js` tests pass | Not reached. Every run so far failed in a prerequisite generator before the tests started. |
| Dev app on port 6064 boots with canvas and panels | Blocked on the activation. The serve route is ready: `📜️dev-draw-react.sh`, which goes through `repo run`. |
| Draw, colour change, undo and redo, in English and German | Blocked on the serve. |

Two runs are in progress, both with `--source=snapshot`: the activation (log `🗑️generated/activate-draw-react.txt`) and the draw-js test (log `draw-js-test-dec08c.log`). Both are still reading the project graph.

## Expected finish

Honest estimate: **not before about 06:00–08:00 today, and only if nothing new breaks.**
- One graph planning pass takes 30–95 minutes on this 16 GB host.
- Executing the 30-task activation chain takes about 15–30 minutes, more if the Wasm components have to be rebuilt.
- The browser verification takes about 30 minutes.

During this session every pass so far has turned up a new blocker. Each fix then cost another full planning pass.

## Problems found and fixed

| # | Problem | Fix | By |
| --- | --- | --- | --- |
| 1 | The installed `repo` was a stale launcher, so every command refused with `Source binding required`. | Bootstrap setup, after the fixes below. | me |
| 2 | The json-text crate pointed one level too high for its discovery dependency, so `cargo fetch` failed. | Corrected the path in its `Cargo.toml`. | me |
| 3 | `targets.rs` was missing from the graph producer crate. | Wrote the module with 22 tests. | Sonnet agent |
| 4 | The graph budget had no rows for the Draw react targets. | Added two budget rows. | me |
| 5 | Nested `repo cargo` refused with `Repository Cargo ingress unavailable`: private caller variables leaked into the child. | `nativeCargoEnvironmentV1`, with fixture tests and a cross-check against the Rust admission. | me |
| 6 | `cargo-nextest` was not on the nested child's PATH. | The pinned tool directories now lead PATH. | Sonnet agent |
| 7 | Inherited capacity grants were refused because they had no `revision`. | Native fix by a peer; I rebuilt the native CLI. | peer + me |
| 8 | Offline `cargo metadata` used `~/.cargo`, so `ahash` was missing. | `bind_cargo_home` by a peer; I rebuilt again. | peer + me |
| 9 | `profile prototype is not defined`: manifests no longer carry profiles. | `runNativeCargoTestsV1` and `runNativeCargoLintV1` insert the rendered `--config profile.*` selectors, through the admission provider port. | Sonnet agent |
| 10 | A stale, unowned `native-transpile` artifact directory blocked publication. | Removed it; it is machine cache. | me |
| 11 | `readNativeCallerAuthorityV1` was used without being imported, after a peer edit. | Added the import. | me |
| 12 | A graph service host had run for 7.5 hours on pre-edit code, so every run restarted as stale. | Killed it. | me |
| 13 | Zombie `repo run` processes held capacity reservations. | Killed them. | me |

There were also peer half-edits I waited out rather than patched: the owner-checkpoint `Retention` schema, the host-capacity `gates` policy, and `sizeHostNeedV1`.

## Anticipated next

- **A missing module from a peer.** `🚉️land/📖️live-read/🟦️.ts` is still missing. Any run whose closure imports it will fail.
- **Unverified profile fix.** The fix for #9 has never compiled for real; a real nested run is still needed.
- **Possible Wasm rebuild.** The Draw guest artifacts on disk are from Dec 4 (167 MB core). If the activation must rebuild the Wasm component, that is the heaviest step, at about 6 GB peak.
- **Browser journeys.** Earlier tickets saw camera-cancel faults and PNG export timeouts. These may come back during verification.

## Resource use: honestly, not saturated

- **Throughput:** the bottleneck is one graph slice worker per host plus memory admission, with a 3.3 GB floor on a 16 GB host. Running more `repo run`s in parallel makes things slower: they queue for the same slot and the same memory, and pushed the load to 23 with swapping.
- **Agents:** two Sonnet agent runs, for `targets.rs` and for nested Cargo. I used no Haiku agents, because there was little independent read-only work while every path sat on one queue.
- **Fleet:** not used. Runs did publish sealed graphs to the fleet, but no remote execution took load off this host.
- **Idle time:** much wall-clock time was spent waiting on planning passes, and part of it was spent re-planning after peer churn invalidated a run.

## Clean long-term speed-ups

1. **Make planning incremental and persistent.** Owner checkpoints were often restored at 0. Every edit, and even a restart of the service host, cost 30–95 minutes. Make checkpoints survive service restarts and invalidate them per owner, not per graph. This is the largest single win.
2. **Let execution reuse a sealed plan.** A plan answered for one snapshot should serve every run whose input closure is unchanged. That would cover the draw-js test and the activation, which share most of their tasks. Today each run plans on its own.
3. **Pin each run to a consistent implementation.** Snapshot runs still failed on "derivative source changed" and stale Nx projection checks against the live tree.
   - Execution should read only the snapshot, with no live re-checks for tool code.
   - The resident services should be keyed by implementation digest, and a new one started for a new digest, instead of reusing a host that is hours old.
4. **Land multi-file changes atomically.** Peers repeatedly left half-applied changes for minutes: a schema before its data, an import before its export, a module before its file. Each half-state broke every run on 50+ machines. Stage changes and publish them as one rename, or gate them on an import, typecheck and schema check before replication.
5. **Use one owner for nested tool environments.** Variable filtering, tool PATH, `CARGO_HOME`, profiles and capacity grants were each fixed separately, in separate layers. Make one schema-defined "nested native child contract", with one implementation per language and a shared fixture.
6. **Offload heavy work to the fleet.** Graph slices and Cargo or Wasm builds should go to idle fleet machines with more memory. A 16 GB host cannot run planning and compilation at the same time.
7. **Name the cause of a failure.** Many failures surfaced as generic `exit 1` or `exit 2` nx failures. The structured refusal and its cause should reach the top-level summary, so finding a cause takes one read, not a log hunt.
8. **Clean up processes and reservations automatically.** Killed or failed runs left `repo run` processes and reservations alive for hours. A run's grant should end when its process tree ends.
