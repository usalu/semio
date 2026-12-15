# 📈️ Progress: Semio MCP End to End, 2026-12-15 14:20

## Where we are

Latest results per flow:

| Flow | Result | Blocked by |
|---|---|---|
| surface | 22/22 ✅ | |
| gaps | 30/30 ✅ | |
| no-artifact | PASS ✅ | |
| e2e-fast | 37/39 | Inference cancel; the gis cancel fix is built into no component yet |
| e2e | 48/66 | Wire-loan (2), retirement cascade (5), cancel (2) |
| validate | 3/4 | Note export: wire-loan |
| note-export | 1/2 | Wire-loan |
| note-actions | 11/26 | Wire-loan, then the retirement cascade |
| framework-capability | 3/13 | Wire-loan, then the retirement cascade |
| ui-shell | not started | Needs the playground shell plus the browser |

- The **gateway** has been rebuilt (02:17) with every host-side fix: actor-failure normalisation, poll-session retirement, per-inference channel, frozen-scalar escrow.
- Every remaining failure has a known root cause with a fix already in the tree. Only the components carrying those fixes are missing.
  - **Wire-loan invariant:** fixed in the note guest component. Retrying admission after the input has returned is no longer refused. The fix is `refuses_wire_loan`, and the test passes. Errors now name their real cause, so this was found within minutes.
  - **Retirement cascade:** a consequence of the wire-loan failure, so it is expected to disappear with it.
  - **Inference cancel:** the gis fold checks the cancel token on every work unit, but that is not built into any component yet.

## Current run

The **chain19** script builds `note` and then `gis`, then reruns all 9 flows.

- **Status at 14:20:** the note build has compiled 904 units and reused 958. It is waiting for 324 MB of grant growth for the final `semio_hub_note_component` crate, which needs about 6.8 GB. Another job's graph-plan holds 3.6 GB.

## ETA

| Step | Expected |
|---|---|
| note | about 15:00 |
| gis | about 16:00 |
| flows | about 16:30 |
| ui-shell flow | about 18:00 |
| Wrap-up | after that |

Each build has failed for an infrastructure reason so far, so these times assume no new peer breakage.

## Problems hit and fixed since the last report (all in the shared tree, logged in coordination.md)

The component builds lost about 10 h to infrastructure, not to semio MCP code.

| # | Problem | Fix |
|---|---|---|
| 1 | Peer half-edits broke the gateway build: lane-store import path, missing `semio-plugin-publication-mounted` dependency, stale `false` argument after a signature change | Reconciled; the gateway built at 02:17 |
| 2 | Admission protocol digest: `growthNeeded` was added to and removed from the `HeadroomV1` wire, but the manifest was not restamped, so every native build was refused | Restamped; the watcher `🛡️protocol-stamp-2026-12-15.sh` keeps it equal to the live digest |
| 3 | g1-server republishes a stale manifest every cycle | Reported, with evidence from adopt-journal; the watcher above corrects it |
| 4 | Nested graph-plan refused as an "ancestor deadlock" on an idle host | `hostAncestorOverrideV1`, promoted |
| 5 | Graph-plan starved: its own-process `interactive-service` counted as a foreign grant, and the gate booked the wanted 6.2 GB instead of the least need of 1.7 GB | Own-process grants count as kin, and the gate books the least need; promoted |
| 6 | The warden killed a build driver within its grant (1.6 of 3.8 GB) at the swap ceiling | Within-grant cancel-only subjects rank last and are cancelled only when the host is dire; promoted |
| 7 | The readiness `workspace` stage (norm-din4108 + repo-mcp) ran as an interactive 6.4 GB / 1 h grant after every promotion | Now the `speculative` class: it yields and is the warden's first victim; promoted |
| 8 | Cache headroom retirement threw on a committed Dec 8 plan with old `np/<24hex>.json` names, failing every foreground build | Committed plans are settled by their authenticated plan, and housekeeping can no longer fail the command; promoted |
| 9 | The replica entry imported `./🧩️gate-closure/🟨️.mjs`, a file that exists only once installed, which broke every graph read | Source-tree re-export shim; promoted |
| 10 | Lane image "busy" on birth for 31 min: the lane runner's error text didn't match the image rules, so `lsof` status 1 (no holder) read as "held" | Lane ports use the shared runner; promoted |
| 11 | A promotion SIGTERMs builds in flight | Promote only between builds; agents now check with `pgrep` first |
| 12 | The flow file was reverted to fixed artifact ids, which collided with earlier runs | Per-run ids restored |
| 13 | `build-retry.sh` didn't retry transient infrastructure failures | It now also retries capacity tempfail, stalls, outside SIGTERM and lane-image birth failures |

**Still open:** a gis build hung for 40 min in an Nx graph-pool wait without a proven cause. `🔭️lease-watch-2026-12-15.sh` logs graph leases every 5 min in case it happens again.

## Anticipated

- After note and gis: the wire-loan, retirement and cancel failures should clear.
- **If the export still fails,** the next suspect is the known gap: a first admission that fails is rejected again by `dispatch_header_step` at its `origin.is_some()` check.
- **Inference cancel latency:** origin registration and retirement in `infer_real` have no cancel checks, and each inference takes 53 s without explanation.
- **ui-shell:** about 40 min of playground build, then the browser flow.
- **Near crate limits:** `semio-ui-contract-values` is at 96% of its byte limit and `semio-framework-job-context-step` at 91%. Both will need splitting soon.
- **Unrelated test failures left to their owners:**
  - host-capacity gate tests, "quiet"/"upgrade" (4 failing)
  - closures suites: `🪟️window` text drift, `remount-identity`, `generation`
- **Fleet content store answered 507 (out of storage):** fleet offload of big units fails, so they fall back to local memory.

## Resource use

- **Agents:** 10 Sonnet agents today, each on one independent infrastructure root cause, all finished with tests. Several ran in parallel with builds.
- **The 16 GiB host is the hard limit:**
  - One component build (6–7 GB) plus a graph-plan (3–6 GB) saturates it.
  - A second concurrent build would only trigger the warden, which is what caused today's lost hours. Builds are therefore serialized on purpose.
  - Agents do analysis and bun tests during builds, and no parallel cargo runs.
- **Idle time** was mostly waiting for memory held by other work: the readiness build, peers' run-many, and graph-plan. Fixes 4–7 address that structurally.

## Long-term ways to make future agents faster

1. **Atomic multi-file edits for peers.** Most breakages today were half-landed peer edits: a renamed signature with its callers left behind, a dependency used but not declared, a wire schema changed without restamping, an import of an install-only file. The replica should land an edit set atomically. Until then, `repo` should run a fast "graph + typecheck" gate per file save and reject saves that break the graph.
2. **Stale-republish fix in the replica.** Today g1-server, and yesterday g1-m12 and g1-m15, re-put old content with fresh hlcs. The receiver should compare content ancestry (base hash), not hlc against mtime.
3. **Promotion must not kill in-flight builds.** Seal new code for new runs, and drain the old service instead of sending SIGTERM to running work.
4. **Derived values are never hand-maintained.** Digests, protocol stamps and closure names should be generated at build time from their schema, so one edit can't desync them.
5. **Prebuilt component artifacts from the fleet.** A 1–2 h local Rust build of note and gis per test cycle is the dominant cost. CI-like fleet machines with more memory should publish components keyed by input hash, so agents fetch instead of build. This needs the fleet content store to have capacity: it is answering 507 now.
6. **Housekeeping is never fatal.** Cache retirement, readiness and headroom must degrade to "skip", never fail the foreground command. Fix 8 does this for one path; it should be a framework rule with a lint.
7. **Machine size.** Agent hosts with 16 GiB can't run gateway, component and graph work concurrently. 32–64 GiB hosts, or a remote build tier, would remove most of today's waits.
8. **Errors that name the cause.** The actor-failure normalisation turned "compound or non-fault failure" into the exact invariant, and its root cause was found in minutes. Every refusal should carry its cause, the way that one now does.
