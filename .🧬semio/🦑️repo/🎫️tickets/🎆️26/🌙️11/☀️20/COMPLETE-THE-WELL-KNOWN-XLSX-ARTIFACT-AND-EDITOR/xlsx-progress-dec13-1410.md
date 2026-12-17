# XLSX progress and development speed

December 13, 2026 at 14:10 Europe/Berlin.

## What works today

The strongest end-to-end result is from an earlier isolated macOS revision. The registered editor passed mixed paste, save, independent Calamine read, archive reopen, undo and redo in run `20261212T214059366Z-93489-rrk395`. The mounted Store suite then passed 26 of 26 in 65.50 seconds after compilation, run `20261212T220304839Z-25191-fnrjkz`. That revision uses the synchronous array planner. The current editor selector still sends `ReplaceArrayCells` through the cold preparation path for publication and replay.

Recent work is staged in the ticket. These checks mount portions of the actual Rust implementation with modeled effects, Store transport or branch owners as described in each fixture.

| Scope | Latest result |
| --- | --- |
| Retained transaction routing | The aggregate now admits exactly one forward or restore branch after source qualification and routes a stale request to a typed refusal. 18 focused tests passed across base and Strict configurations in `20261213T124711071Z-94759-gd21xl`. |
| Restore and undo | Original worksheet ingress passed 17 tests in `20261213T125326101Z-99748-kiaxwc`. The restore branch passed nine tests in `20261213T125326096Z-99747-6uihs4`. Its publication and inverse handoff bind the original worksheet route and retain cancellable ownership until the reply settles. |
| Forward paste | The common Store group witness and its scanner passed 16 tests in `20261213T130432278Z-7784-lxymq3`. The private worksheet copy and frame passed ten tests in `20261213T130415191Z-7596-iyv62w`, including transfer of an edited copy while preserving the original and draining cancellation. The existing-cell row bridge and sparse insertion of missing cells and rows are the next forward steps. |
| Browser and platforms | The English and German array-paste script transpiles. Its real browser workflow, Linux and Windows native runs, and the current exact-revision integrated macOS run are pending. |

[Previous evidence and baseline](xlsx-progress-and-development-speed-dec13.md) · [Registration and crate boundary audit](store-restore-registration-audit-dec13.md)

## Problems found and fixed

- Forward scan and restore initially carried different nominal Store group types. The staged composition now has one canonical scanner and witness. Forward scanning can close with its original issuer and its own scratch state, without borrowing the workbook again. [Prior forward work](store-forward-candidate-dec13.md)
- A retained action could receive a grant below its true child demand or leave a pending close tied to a lost source loan. The staged transaction quotes the child demand, keeps the private copy and original effect through cancellation, and advances after the correct reply. This still needs a single registered run with the actual Store scheduler.
- The initial package plan would have created a Cargo cycle. The corrected staging keeps generic route dispatch in retained-store and puts the concrete XLSX owner in the existing mutations package. The registration patch passed six live preimage checks. Those files remain staged while the concrete forward writer and native composition are incomplete.
- Heavy builds stalled at disk admission, and managed collection reclaimed a compiler dependency closure used in earlier native checks. An isolated uploader working-directory fix and a reclaim-order candidate were verified in focused fixtures. They remain undeployed. [Uploader change](fleet-uploader-cwd-candidate-dec13.md)
- This host, g1-m11, is affected by the coordinator’s retirement. The upgrade self-check found a missing native unlink module on the local source cut. The latest fleet snapshot shows a live heartbeat, a disk-guard backoff at repo-mcp stage 2 of 5, and an estimated 155,106 replica events behind a 2,000-event bound. Local changes remain in the ticket and isolated overlays. I left the shared product files, daemon and publication state untouched during this checkpoint. [Convergence evidence](coordinator-convergence-dec13.md)

## What I expect to finish next

1. Compose one registered retained array transaction with forward paste and restore, including populated and vacant destinations, publication, inverse, cancellation and reopen. The leading implementation risk is correct ownership settlement through the real Store scheduler. Sparse insertion and the full scalar and formula matrix must also preserve unrelated worksheet XML.
2. Run the exact source cut through the mounted native editor and the independent workbook reader. The earlier mounted suite took about 66 seconds once compiled. Current compile time and the first usable native runner are unknown. There is no reliable calendar ETA for this milestone.
3. Run real English and German browser workflows and the macOS, Linux, Windows and devcontainer acceptance matrix. Measure paste, undo, save, reopen, cancellation turnaround and peak memory on representative dense and sparse workbooks. Earlier 16,384-cell tests measured portions of the workflow. The new composed path has no end-to-end performance result. Its private copy still carries a worksheet-size cost to investigate. Full productivity and performance readiness therefore have no reliable finish date yet.

## Resource use

The main session and three delegated workers occupied all four local agent slots during this checkpoint. The implementation worker continued the row bridge while two workers independently checked release gates and build admission. Main-session model routing is unverified.

At 14:08 Europe/Berlin on the ten-core, 16 GiB macOS host, load was 3.36 with normal pressure and about 6.85 GiB available memory. Two grants were active, with no waiters or lease cycles. Disk had 1.82 GiB free against the 13.50 GiB hard floor. Managed collection was already running. Fleet telemetry counted zero ready workers, one working, 15 silent, two offline and one absent. CPU and memory were below saturation. More local compiler processes would hit the same disk guard. Small fixtures, source audits and isolated implementation can still make progress under that limit.

## Highest-leverage development improvements

1. **Run narrow native targets on a reproducible source snapshot.** Give repo a crate-qualified XLSX acceptance target that drives real Store replies, cancellation and inverse through one workbook fixture. Record the source digest, dependency closure, target, toolchain and features. Use the same frozen inputs for local and fleet execution. Keep the larger browser and Office-reader checks on that identity. Measure queue p95 and cold and warm time to the first actionable test result.
2. **Preserve active compiler closures and admit work by measured peaks.** Give each run a durable lease on its input and output closure. Verify the small closure before launching a compiler. Schedule against measured temporary storage, RAM and destination capacity with qualified remote fallback. Reclaim unused content toward a byte target and report the lease or pin holding space. Pair this with resumable uploader drain and replay so maintenance can release mounts safely. Measure warm cache reuse, bytes reclaimed per minute and rebuilds caused by collection.
3. **Make fleet recovery carry proof.** Have the supervisor acknowledge the running daemon version and handoff, seal local pending work before catch-up, and expose the coordinator’s accepted cursor and publication receipt. Workers become eligible for build scheduling when their source snapshot and capability match. Shared writes require the separately authorized publish guard. Measure time to recover a worker and time to the first accepted build.
4. **Give worksheet edits one bounded ownership path.** Reuse the same source, candidate, publication, inverse and retirement contracts across ordinary edits and bulk operations. Make the data structure and indexes support work proportional to touched rows and occupied cells. Verify it by changing total workbook size while holding the edited range fixed, and track paste p95, peak resident memory and cancel-to-idle p95.
5. **Publish reusable acceptance evidence.** Write a portable repo receipt with the exact source identity, platform, test IDs, third-party oracle, elapsed time, memory peak and reproduction command. Connect the receipt to the schema-owned workflow matrix so future agents can see which acceptance results remain valid after a change.

## Latest existing-cell check

The row-bridge fixture passed 22 of 22 in `20261213T130845500Z-10776-9m6jl6`. It authenticates the original row and cell, replaces numeric A4, verifies equal B4 with the mounted scalar writer, preserves foreign siblings, and checks rejected grants and rollback. The fixture models the worksheet copy, and the next check mounts its exact write methods. Sparse insertion and the complete native owner still remain open. [Performance and reproducibility audit](xlsx-performance-gates-audit-dec13.md)
