# Worker memory admission on December 12, 2026

The host-capacity gate handled a warden hold before it evaluated normal memory admission. A fresh, sustained hold could therefore defer a request beyond its admission deadline. The staged gate reuses the immutable host sizing check and the authored priority deadlines on this path. It immediately refuses a statically impossible reservation, waits for feasible requests while the warden recovers, and returns a localized typed refusal when the hold reaches the deadline.

The remote scheduler treated platform compatibility alone as evidence that an action could eventually run. The staged scheduler also checks the declared peak against each compatible worker’s reported physical memory after applicable floors and reserves. An absent, expired, or incomplete report remains eligible. Current free memory and pressure are still handled by the ordinary placement and worker admission logic.

## Verification

- Executed the actual TypeScript host gate with the staged source and schema in an isolated tree. The 20,000 MB request on a 16,384 MB host returned `memoryNeverFits` after one sample. A feasible request admitted after the hold cleared. A feasible request held past its deadline returned `memoryWardenWaitedOut`. Every case left the waiter directory empty. The fixture expectations agree with the in-memory SQLite oracle.
- On the baseline host gate, the impossible request waited until the hold cleared. The feasible request held past its deadline ran once the hold cleared. The latter caused the regression probe to fail.
- The scheduler predicate passed seven cases and 14 assertions against its in-memory SQLite oracle. The baseline failed the first oversize case. This proof executes the placement predicate and leaves scheduler service integration and fleet rollout pending.
- The managed test route encountered ENOSPC creating queue and source snapshot records, followed by SQLITE_IOERR_SHMOPEN. The focused tests used cached Bun and a 32 MiB RAM volume. No live product source was edited from retired worker g1-m10.

The guards bound waiting in the specific host and fleet cases above. Fleet rollout, cross-platform execution, and production verification of sustained pressure remain open. The local volume also remains critically full. Cleaning the reproducible uv download cache recovered only a few MiB of physical allocation.

## Coordinator convergence

The replica reports g1-m10 retired, its daemon stopped, and incoming applies blocked by the local 4.3 GiB disk reserve. The exact-path comparison folded 31,264 post-snapshot journal events. The two scheduler bases matched the coordinator. The host gate and schema had newer coordinator versions, so the final stage replays only the admission edits on those verified blobs. Its four base hashes match the captured coordinator view and its SHA-256 is `f0d2a481d873a9ed834ec09bfb63daf3de6e792f30a52225fea640934a9b9431`.

The [coordinator-based stage](🗑️generated/worker-memory-admission-coordinator-dec12.zip) passed the same gate and scheduler probes. The gate proof also used verified coordinator versions of the decision, warden, and status modules. The coordinator baseline still ran work after the warden hold crossed its deadline. Source files in the live worktree were left intact. Removing seven-day-old HTTP cache entries from an inactive Firefox cache raised available disk space to 498 MiB. The replica reserve and full managed build remain blocked.

The managed `repo land check` run `20261212T170732247Z-10080-ilxude` refused the two coordinator-based host files against this replica’s older local checkout before running its build gates. That refusal confirms the stale-base protection. No files were applied. The stage must be checked on a checkout carrying the verified coordinator bases.
