# FWC: why every fleet_run_* says worker-checkout-unavailable (round 2 below)

Round 1 verdict: STATE, not a dispatcher defect (still true). Round 2 (below) read the native-stage logs, refuted the half-installed-toolchain guess for m12, m14 and m20 and built the diagnostics. No flight was live (FLIGHT 83 LANDED 14:29, none later); no cargo run.

## How a worker becomes a ready checkout candidate
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚀️offload/🛰️remote-operation/🔌️client/🟦️.ts` (line 87) asks `replica.peers(platform, signal, selectedWorker)`; an empty list gives `worker-checkout-unavailable` (line 97; for a named worker the placement decision `ready:false`, schema `🎯️placement/🔣️.json` Fault).
- `peers` (`🚀️offload/🔬️checkout-test/🧭️replica/🟦️.ts` line 113) takes the fleet store readiness rows, drops the own origin, keeps the platform match, then applies `checkoutPeerEligibilityV1` (`🧭️replica/🪪️eligibility/🟦️.ts` + `🔣️.json`, Python oracle `🐍️.py`).
- Eligible only if: the readiness record has `liveness == ready` (and does not publish refusal `stale-launcher`), OR the worker polls the scheduler live (at most 30 s old) with the same sealed code digest and platform key as this machine. A stale or missing record alone never counts.
- `ready` liveness needs the worker to have finished all 5 stages (native, repo-mcp, ..., workspace) with a fresh beat. Retirement, probation and puts do not appear anywhere in this path (no "retire" in the ready sidecar, nothing in the eligibility table). So retired-for-puts workers are not excluded by this rule, and a read-only carve-out is not the issue.

## Observed state (fleet_status 14 Dec ~19:00, counts: ready 0, working 4, silent 13, offline 2, absent 1)
| worker | liveness | stage | why not a candidate |
|---|---|---|---|
| g1-m12 | working, beat 2 s | native (1/5), attempts 3 | still in the bootstrap `setup` stage (timeout 2 h), never reached ready; no poll with matching code (health revision of m12 is the old OPS1c-20261208 tree) |
| g1-m14 | working | native (1/5), attempts 81, 6 failed in 12 h | same; it keeps restarting the native stage |
| g1-m20 | working | native (1/5), attempts 0 | fresh joiner, first boot, still in the native stage; host name duplicate (uelis-mac-mini, same label as m01 and m19) |
| g1-m11 | working | repo-mcp (2/5), attempts 870, 28 failed in 12 h | past native but never past repo-mcp; not asked but also not ready |
| g1-server | the dispatcher itself | | own origin is always dropped from peers |
| m01 m02 m03 m04 m06 m07 m08 m10 m13 m15 m16 m17 m18 | silent | see below | beat stale hours to days (m03 5.4 h, m15 5.4 h, others 20 h to 6 days) |
| m05 m19 | offline | | no sign of life for 16 h and more (m19 last fault: repo-cli lib compile error) |
| m09 | absent | | enrolled, never wrote a record |
So: g1-m20 IS a known worker (fresh, working, 0 attempts). `any` fails because no row is ready at all. Zero workers are ready; none is a healthy candidate.

Faults published by the silent ones (each needs its own fix, not mine): m02 stage-failed (vitest/config "Concrete captured workspace path required"), m06 source-transient (launcher shim 🟨️.mjs missing), m07 stage-failed (Unowned Cargo compiler configuration flag), m08 replica-stalled (693k events queued, restart replica daemon), m10 stage-failed (EACCES lstat Cargo.toml), m16 and m17 disk-collecting (free 0.5 GB and 2.4 GB), m18 disk guard (4.4 GB free, swap 32 GB), m13 memory danger, m05/m19 off.

## What each candidate needs
- m12, m14, m20: finish the `native` stage. The native stage is `repo ... setup` (bootstrap, pinned Rust toolchain). RED2 found the stable toolchain half-installed since 27 Nov and TVF found the same class of defect; setup repair (uninstall and reinstall when cargo/rustc/rustdoc missing) is written in the bootstrap scripts but not live until the INSTALL REQUEST (TVF) lands. Plausible but UNPROVEN cause of the repeating native attempts; the readiness record carries no fault text for these three, so I cannot name the failing step from the store. Ask the worker through the mesh gate (`status`) for the stage log, or wait for the stage timeout. m14 has 81 attempts, the stage keeps failing.
- Once a worker reaches the last stage it needs a fresh `ready` record with beat under the freshness limit and, for the poll route, the same code digest as g1-server (tree-20261214T1200); m12 and others still report the old revision.
- Fleet wide: 13 workers silent for hours is the larger blocker (operator-actions-1212.md), not retirement.

## Done
- Traced the full path (client, replica peers, eligibility table and oracle), read fleet_status summary and detail for all workers.
- Confirmed no retirement coupling in readiness.

## Verified by
Reading code and two live `fleet status` reads (summary via MCP, detail via `repo fleet status --json --section workers --detail`). Nothing was run against workers; no verb sent.

## Not done
- No lift, no retire. (Round 1 proposed the hardening that round 2 built.) Original proposal: `worker-checkout-unavailable` could carry the per-worker reasons that `checkoutPeerEligibilityV1` already computes (en/de text exists: record-stale "not ready (working)", no-evidence, poll-stale), so the caller sees "m12 working in stage native 1/5" instead of a bare fault. Candidate for a later lane; schema Fault would stay, details field is new.


# Round 2

## 1. Native-stage logs of g1-m12, g1-m14, g1-m20: nothing failed, the stage is compiling
Sources (read only): mesh gate `status` and `log` (`mesh.mjs call <origin> status|log`; they show only the replica daemon, health and boot files, NOT the readiness sidecar's stage log), and the fleet store on g1-server, which holds exactly what each worker publishes: `/Users/Shared/semio-store/v1/origins/<origin>/ready.json` and `ready-log-native.txt` (the native-stage log, republished every few seconds).
- All three: `state running`, stage `native` (1/5), `exit null`, `refusal null`, `fault null`, reason `adopted` ("Adopted stage native, which was already running; not restarted"), peak memory about 6 GB, replica daemon healthy (phase running, native code f86747eab153 = the code of flight 83, gate ok).
- The log of each is the cargo build of the repo binary: `[artifact-rust:...⌨️cli/📦️packages/🦀️rust/Cargo.toml:build] still running after N s`, `compiler-artifact` lines for `semio-framework-*` crates, `[script] build:neutral-child`, `[admission] unit semio_framework_repo_cli needs about 2193 MB but its memory grant is 2048 MB ... grant grew`, `[repository:command] still running after 1362 s` (m20, 17:21 UTC; m12 230 s, m14 310 s into their current attempt). rustup/cargo/rustc ran, so no half-installed toolchain: the TVF hypothesis is REFUTED for these three (only the compile warning flood and no `error`, `could not compile`, rustup or EACCES line in any of the three logs). The `native` stage timeout is 2 h; at 17:37 UTC all three are still in it. So they are not failing, they are building the new repo binary on 16 GB minis (2 GB memory grants, 3 parallel builds of the same crate on a machine fleet that rebuilds after every landing).
- Why m14 shows `attempts 81` and `failed 6` in 12 h but no fault now: earlier attempts did fail (the record counts them), but the running record published `fault null` and `exit null` while a new attempt runs, so the reason of the earlier failures was invisible exactly when someone looked. The cause of those 6 earlier failures is not recoverable from the store (the log is overwritten per attempt); it is NOT proven to be the toolchain.
- Open question (not decided): whether the full native build, repeated per landing, can ever finish before the next landing makes workers rebuild. That is the real throughput blocker for remote work and needs the build time of one native stage on these machines, not read here.

## 2. Failure reason in the readiness record (done)
Gap found: the record has `fault` (first error line of a failed stage) but the running update overwrote it (`tail:[]`, `exit:null`, and the old `fault` stayed only by accident), so the reason of the previous failed attempt vanished while the next attempt runs, which is the state a worker is in most of the time.
- Schema first (`🛰️sidecar/🚦️ready/🧬️schema/🔣️.json`, `ReadyStatus`): new `lastFailure` = null or {stage, atMs, exit, code, fault}, kept while the next attempt runs; a running stage now publishes `fault null` (its own) and `lastFailure` (the previous attempt's).
- TS twin: `🟦️.ts` type `ReadyLastFailureV1`, running update sets `lastFailure` from the failure state. Worker row reader `🩺️workers/🟦️.ts`: row has `lastFault`.
- The fault text is the existing bilingual-neutral first error line of the log; the refusal text of the record (en/de) is unchanged. The sidecar is TS only (native source is TS, no Rust twin exists for the record writer); the Rust fleet-status reader ignores the new property (no deny_unknown_fields) and was not changed.

## 3. worker-checkout-unavailable carries per-worker reasons (done)
- `🚀️offload/🔬️checkout-test/🧭️replica/🪪️eligibility`: `🔣️.json` new `why` table (en, de, limits: 6 workers, fault cut at 160 characters), `checkoutPeerWhyV1` in `🟦️.ts`, shared vectors `🧪️why.json` (8 cases), independent Python oracle `🐍️why.py`.
- `🧭️replica/🟦️.ts`: `inspect` splits the observed workers into eligible and refused once; `peers` unchanged in behaviour, new `refused(platform, signal, origin)` returns the reasons in en and de.
- `🛰️remote-operation`: schema text `no ready checkout candidate for {worker}{why}` / `Kein bereiter Checkout-Kandidat für {worker}{why}`; `remoteFaultV1` takes optional per-language variables; the client asks `replica.refused` for both the empty `any` placement and the named worker (a failing or missing reader gives the old text). Result example: `no ready checkout candidate for darwin-arm64: g1-m12 working in stage native 1/5; g1-m14 working in stage native 1/5: its previous attempt failed with: error: boom`.
- The placement decision law (Rust twin `🎯️placement/🦀️.rs`, same vectors) is unchanged: the fault code is the same, only the text carries detail, so there is no Rust change for item 3. The eligibility policy has no Rust twin (TS plus Python oracle, as before).

## Verified by
`repo test-file` (bun): eligibility 6/0 (incl. why vectors against the Python oracle), replica 10/0 (new real-store test), remote-operation 38/0 and fleet-ranking 8/0 (new test: both languages, named worker, no replica method, throwing reader), workers 4/0 (lastFault), sidecar ready 71 pass / 1 fail: the failure is `a native stage that ends 0 without leaving the repo binary ... found in the launcher directory too` (a launcher seed path assertion), failed identically before my edits (first run), not touched. The new sidecar test ran red first (lastFailure undefined), then green. Eligibility why tests were written before the function (red: export missing). The replica and client tests for item 3 were written after the code (not red first). Not run: Rust crates (none changed), the live worker (tool code is the promoted snapshot).

## Not done
- No flight, so nothing of round 2 is live; workers keep the old record shape until the install.
- The exact reason of m14's 6 earlier failed attempts, and the build time of a native stage.
- m12/m14/m20 are still building; check `ready-log-native.txt` after the 2 h stage timeout or when they reach `repo-mcp`.

## INSTALL REQUEST (FWC)
Ready sidecar: `🛰️sidecar/🚦️ready/🧬️schema/🔣️.json`, `🟦️.ts`, `🩺️workers/🟦️.ts` + tests (`🧪️tests/🟦️.ts`, `🩺️workers/🧪️tests/🟦️.ts`). Replica view: `🚀️offload/🔬️checkout-test/🧭️replica/🟦️.ts`, `🪪️eligibility/` (`🔣️.json`, `🟦️.ts`, `🐍️why.py`, `🧪️why.json`, `🧪️tests/🟦️.ts`), `🧭️replica/🧪️tests/🟦️.ts`. Remote operation: `🛰️remote-operation/🧬️schema/🔣️.json`, `📐️policy/🟦️.ts`, `🔌️client/🟦️.ts`, `🧪️tests/fleet-ranking.test.ts`. TS only, no Rust rebuild needed; each worker's sidecar must restart to publish `lastFailure`.
