# Progress, Problems and Speed Report

Snapshot: 2026-12-08 03:05 CET. This replaces the 2026-12-07 14:30 snapshot.

## Progress on the CAD plugin

| Area | State | Evidence |
|---|---|---|
| CAD assets (typologies, interactions, actions, examples, i18n) | Done | `asset-audit.md`, `asset-fixes.md` |
| Every interaction commits natively (Rust/TS parity, 152 shared cases) | Done | `commit-families-audit.md` |
| TypeScript plugin and dev CAD tests | Green | `ts-reverification.md` |
| Rust bridge, world model, artifact workspace (72), structure, building, spatial, energy, guest wasm | **All green**, exit 0. Three real defects fixed: the `measure.volume` catalog entry, the shape pin 37→38, and the world test gate | `rust-status.md` |
| Hub mutations, fixture drift, TS ingress tests | Green (112, 6, 3) | `hub-status.md` |
| Hub CAD convergence law (short connection drop) | **Green** (6) | `hub-status.md` |
| Hub `cad-convergence-laws`, registered surfaces, surface, assembly; live-e2e typecheck | Running. Root-cause fixes are in (stderr tail, composition preparation order, typegen route, launcher pick). Earlier runs were killed by the warden, out of disk (ENOSPC), or hit others' half-landed edits | `hub-status.md` |
| Live authenticated hub e2e | Not run: it needs a release hub build that this 16 GB host cannot admit | `hub-status.md` |
| Acceptance battery: boot, then Box / Move / Column / Wall with preview, commit and undo, in en and de | Written; contract test green (6). Waits for :6020 | `e2e-battery.md` |
| Live app: activation, serve :6020, boot probe, battery | Activation is in its graph slice (1093 of 1117 owners). Fixes so far: graph plan memory, authorizer source root, stale artifact directories (now self-healing) | `app-e2e-status.md` |

## Expected completion

The remaining steps are the live activation, then serve, battery and the four hub files, and the daemon-split reruns. Every one of them is gated by host memory and by tree churn, not by code work. If the host stays stable and the activation gets through: activation in 1–2 h, then serve plus battery in about 1 h (UI defects are likely). The hub files and daemon reruns run in parallel, about 2–4 h with kills and retries. **Realistic: 3–6 h.**

## Problems faced and fixed (root cause, with tests)

### This round (2026-12-07 14:30 → 2026-12-08 03:00)

| Problem | Fix | Report |
|---|---|---|
| The stable `~/.local/bin/repo` was stale (1.0.0) | 1.1.0 activated. The repo-cli split (launcher-context, limits-command) brings `maxActiveLines` back to 18500. The Go and TS guard tests pass | `repo-cli-restore.md` |
| Missing `targets.rs` (an abandoned edit) blocked setup | Rebuilt from its call sites, with regenerated vectors | `repo-cli-restore.md` |
| "Immutable Store input directory changed" | A fleet-restored generation is sealed from 0700 to 0500. The fence now accepts permissions that stay the same or shrink, and still refuses replacement or widening | `repo-cli-restore.md` |
| Nested launches picked a seed or stale launcher by directory order | `readyRepoBinaryV1` picks by version handshake against `minimumLauncher`; tested with both orders (63 pass) | `daemon-crate-boundary.md` |
| The native cargo gate refused nested calls that inherit the snapshot environment | Falls through to the front door, with a Rust unit test (pending the native rebuild) | `daemon-crate-boundary.md` |
| `repo cargo` exited 1 because a generated build.rs source was not attested | The `cfg` moved onto the include items so the static scan sees inactive includes; tested (50) | `host-memory-safety.md` |
| The warden's `swap-exhausted` triggers broke the strict typecheck | The trigger union is derived from the schema, with no casts | `host-memory-safety.md` |
| "No warden is running" while it was running | Version skew: older sealed code rejected newer alarm records, so admission could also see the warden as absent. The state reader is fixed and tested | `host-memory-safety.md` |
| The disk reclaimer was futile 198 times and freed 0 B | Partitions were not mapped to ledger areas. All are mapped now, with a test | `disk-capacity.md` |
| Build lane image full at 12 GiB (ENOSPC) | Lanes with no history are now sized from the largest lane. macOS can't grow an image during a build; documented | `disk-capacity.md` |
| Authorizer compile refused snapshot lanes | Uses the shared caller-checkout law, with a positive snapshot test | `app-e2e-status.md` |
| Stale pre-marker artifact directories blocked publication fleet-wide | The publisher retires unmarked leftovers of its own output, and still refuses foreign bytes; tested | `app-e2e-status.md` |
| Owner-preparation failures hid the child's error | `OwnedCommandFailure` carries a bounded stderr tail; tested | `hub-status.md` |
| Hub preparation read a not-yet-generated composition | Catalog-definition preparation generates the composition first; tested from an empty folder | `hub-status.md` |
| Typegen through Nx was refused (caller "nx", not "repo") | Routed through the `repo cargo test` verb; tested | `hub-status.md` |
| The `test-file` suite had stale expectations | Fixed, with invariants kept (49 green) | `test-file-suite-failures.md` |
| Duplicate `preparationRoot` in routing (abandoned edit) | Merged; routing tests pass (53) | `host-memory-safety.md` |

### Earlier rounds
See the 2026-12-06/07 entries: the kernel-panic warden hardening, post-crash promotion, crate splits, graph cache shedding, packed settle scope, lane lease root, `dependsOn`, and the replica async scan.

## Anticipated problems

- **Tree churn from other agents** is now the most common failure cause. Half-landed multi-file edits caused about ten failed runs tonight (missing exports, duplicate declarations, missing modules).
- **Memory:** 16 GB holds about one heavy job. Swap was 6.9 of 8 GB at the time of writing, and the warden kills runs.
- **The UI battery** will likely expose UI-level defects.
- **Native `repo` rebuild:** the daemon agent is rebuilding it to activate the cargo-gate fix, and it may expose compile fixes in the new crate splits.
- **The live authenticated e2e** can't run on this host class.

## Resource use

- **Agents:** 5 active (live app, hub, daemon split, warden/capacity, battery/Rust). 9 have run in parallel in total.
- **CPU and memory:** memory is saturated (swap at 6.9 GB, 47% free, warden in enforce). CPU load is 6–8. More parallel heavy work causes warden kills and loses net throughput, so concurrency is deliberately one heavy run per agent.
- **Fleet:** every offload attempt returned `no-idle-machine` ("the sealed implementation of this machine is not the one of its replica"). No heavy run landed remotely this round.
- **Process slips:** a sub-agent closed the shared ticket early and deleted `🗑️generated` mid-run (ticket reopened, folder recreated). Another ran one `git rm --cached`, which touched only the local index.

## Clean long-term solutions for development speed

1. **Atomic multi-file edits in the replicated tree.** Publish an agent's edit set as one replica transaction, and let sealed promotion accept only import-closed states. This was the top failure cause tonight.
2. **Fleet placement that actually works on small hosts.** Fix the replica/sealed-implementation mismatch that makes every worker ineligible. Route jobs over about 2 GB off 16 GB laptops by default.
3. **Admission that matches the warden.** Today admission admits work the warden later kills (reserved vs resident). Use one shared model, and preempt by priority before start rather than killing mid-run.
4. **Resumable heavy runs.** Checkpoint cargo and graph plans, so a warden kill or a churn failure resumes instead of restarting (some reruns took 70 minutes cold).
5. **Warm shared build state** published continuously by the archivist, so lanes don't start cold.
6. **Diagnostics must never swallow a cause.** A lint or test rule: every wrapper error carries a bounded cause or tail. Three such defects were fixed tonight.
7. **Schema-version-tolerant readers between sealed and live code**, for state files that cross versions (the warden status bug).
8. **Self-sizing storage images:** size from learned peaks, grow on a watermark (Linux online, macOS at start), and a reclaimer that is tested against real areas.
9. **One machine-readable verdict line per command** and a `repo wait <run>` primitive, so agents stop grepping logs and stop running duplicate watchers. Tonight that pattern failed twice: once when the logs were deleted, once when an agent stopped without a waiter.
10. **Agent-scoped process and ticket ownership.** Sub-agents can't close a shared ticket or delete a shared generated folder while runs from other agents are still live.
11. **Source-boundary budgets enforced at edit time**, plus a launcher and checkout handshake that self-upgrades (partly done tonight).
