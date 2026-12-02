# Sourcing Verification Audit — 2026-12-01

## Native Build-Script Forecast Audit

The admission estimator starts at `sourceKlocV1`; after the 10-second bound, `estimate` substitutes a conservative forecast: the greater of the unit class ceiling and recorded peak forecast. `unitBudgetKindV1` classifies `bin` as final, so `prettyplease#0.2.37@build_script_build|host|prototype|bin` has a 4096 MB fallback even if its script is tiny. If that unit itself timed out at source, this deterministically explains its forecast; timeouts reported only for other units do not prove it, since the normal cold forecast also receives the final-bin budget. The source-stage delay could be contention, traversal or scheduling; the line does not distinguish them. A safe improvement would base fallback on a separately measured build-script class or trustworthy exact-key history with independent safety tests; neither a blanket small estimate nor a longer timeout is established safe. No build or process was changed.

## Hub Owner Graph Reuse Audit

No supported standalone reuse of an earlier owner plan was identified. `--graph-policy=current` selects the newest sealed graph for graph/show queries; `repo run` still requires its host-service plan and task graph/Rust preparation. `SEMIO_BUILD_REUSE_GRAPH=true` is for an invocation retaining the original graph capability, not a standalone shortcut: the pinned-reader law rejects a missing retained snapshot identity, and neutral children clear graph pin environment. Planner memo carry can reuse an unchanged owner slice across generations only after journal, recheck and pin validation; it is automatic. `--exclude-task-dependencies` does not bypass graph validation. The supported owner task remains `repo run os-hub:local-hub-owner --graph-policy=current ...`; a handwritten old handoff or graph path would not establish the original caller capability or receipt provenance. No launch or process was changed.

## Sourcing Descriptor Difference

ID-aware comparison of staged and committed JSON found the editor's 17 existing IDs moved from `actions` to `commands`: eight document, five appearance and four transfer. The viewer's export and import move likewise. Every moved entry is otherwise identical after removing command `category` and `keybindings: []`. The editor and contribution panels add `framework.panel.artifact` (`sourcing.artifact`, workbench, en Artifact/de Dokument); History remains. No other JSON differences were found. The committed binary is 66,228 bytes, SHA-256 `3ff6f4ea500796c365e7e26623d9e3f2f30347c8650c0d2fcd3c16bec722c9c4`; staged is 66,996 bytes, SHA-256 `f723d0c70024549804d04637670974f83cf011b905f3b393ff25f4c9e5b277a0`. The changes match the documented shell action-to-command and artifact-panel redesign; intent is inferred from that history. No assets were changed by this audit.

## Stage Capacity Accounting Audit

`host-capacity/📏️decision/🟦️.ts:399–405` can book a progressing graph plan's `wantedMegabytes` above its visible reservation until the settled threshold, provided it has not passed the peak-retention test. The unrealized amount subtracted from available memory is effective booked charge minus observed memory; `repo capacity status` displays reserved and observed, not wanted or the effective charge. The reported 3757 MB unrealized with 2957 MB observed is therefore consistent with about 6714 MB booked before other grant contributions, but the available log and status were not the same evaluation snapshot and do not prove the actual wanted value or a double charge. A safe narrow improvement is a per-grant diagnostic from the same evaluation showing wanted, effective charge, observed, unrealized, age and peak/settled state. Reducing the graph reservation policy itself is not justified by these samples. No processes or policy were changed.

## Cargo Broker Overhead Audit

The host grant and compiler broker budget are distinct. Admission computes `max(0, min(physicalBytes - reserve, parentAllowance) - nonCompiler())`, with `nonCompiler()` the largest reported non-rustc build overhead. An idle queued unit that fits the parent grant but not the residual budget can request growth for its prediction plus running units and noncompiler overhead; that rescue uses the bounded overhead wait. On a parent-memory refusal, the rescue marks the unit serial and reschedules it. The 6144 MB grant, 330 MB residual budget and subsequent 899 MB growth cannot by themselves prove double charging; the samples or physical ceiling can differ. Observe serial/stalled and the actual rustc launch before considering a retry. If admission ultimately expires, preserve the logs and use a grant sized for measured unit plus overhead or an eligible remote placement; do not lower safety bounds blindly. No running process was changed.

## Future Wasm Offload Fallback

For a future retry, `repo cargo --store=shared --configuration=prototype --parallelism=2 --offload=distribute -- build --manifest-path 🌎️hub/Cargo.toml -p semio-hub-sourcing-component --lib --target wasm32-wasip2`; alternatively set `SEMIO_OFFLOAD=distribute`. Distribute is already the default. `--offload=pin:<origin>` queues eligible units on one named worker and is a stronger preference; choose a compatible worker with sufficient headroom. Flags precede the Cargo `--` delimiter. `--fresh-lane` gives an empty shared-store lane, but still uses local and fleet unit caches; the normal shared lane retains previous outputs and is less cold. A cache hit need not execute a remote final. The repository snapshots the run, so an exact desired source snapshot must be verified before trusting its result.

Policy admits `wasm32-wasip2` cdylib finals, subject to portable arguments, toolchain, input, worker and service checks. Expensive means predicted at least 120 seconds or 4096 MB; the cold linked-Wasm estimates are 900 seconds and 6144 MB. Distribute waits up to 30 seconds for a suitable worker, polling every two seconds, then may run locally. Input/upload limits are 4 GiB, 8192 inputs; output is limited to 1 GiB and linked-Wasm action duration to 3600 seconds. A pin is not a guarantee of worker acceptance. Inspect the result's offload and fallback reasons.

Status resolved the execution endpoint from fleet facts generation 13; no reliable endpoint URL was captured, so use automatic resolution rather than guessing. At inspection g1-m04 advertised WASI-p2 but had no headroom; fleet reported infrastructure fallbacks and storage pressure. Local editor endpoints are 6081 and 6082; the authentic Hub setup uses 8789, relay control 8791 and Hub-linked editor 6084. No credentials were recorded and the active link was untouched.

## Final-Link Admission Audit

The live final requested 4608 MB growth to a 6144 MB total. At inspection, capacity showed 5281 MB available, a 2048 MB floor and −2693 MB spare after reservations; graph-plan held 3520 MB reserved with 579 MB observed and its progressing inventory estimated about six minutes. Elastic charge decay and graph completion can make room, but 5281 MB physical availability alone leaves only 3233 MB above the floor, so admission is not assured without additional free memory. Scheduler was idle. No supported operation to reroute an already waiting local growth request or lower its demand was found. The remote policy permits eligible wasm cdylib offload generally, but that does not establish rerouting an in-flight local final. Prior ticket evidence measured a 4824 MB peak and a 3800 MB grant was killed; profile changes require another build and have not been measured. No processes were changed.

## Browser Staging and Hub Runner Audit

- `native-wasm-build.sh` selects the newest matching lane artifact with `ls -t`, rather than the specific successful invocation's artifact. Verify exported hash and provenance against the exact successful snapshot before staging.
- `native-stage-modules.ts` logs a descriptor mismatch without failing and stages only discovered owners. Verify all four components and descriptor/receipt hashes before journeys.
- `presence-live.sh` with `S_PRESENCE_PRESTARTED=1` skips credential provisioning; provision both test users against the running owner's data root. Its 6084 readiness curl can accept an existing unrelated listener; verify the listener and serve log before running.
- `serve-sourcing-relay.ts` does not clear inherited `S_LOCAL_ONLY`; unset it for the authenticated Hub run.

## Incremental Rust Wiring Audit

`PluginApp` declares mounted-owner maintenance and close hooks; runtime cleanup pumps call them. `#[dyn_enum(delegate)]` expands every borrowed method into a `PluginAppDelegate` default that forwards to the target, and a blanket `PluginApp` implementation dispatches through the delegate (`🔀️dispatch/🦀️.rs`, `build_typed_delegation`). The coordinator confirmed only the two boolean retry/pending overrides were removed; authored `close_step` and `mounted_owner_close_step` remain, preserving wrapper custody release. The generated boolean methods forward to the inner `VcsArtifactApp`, whose implementation checks the live instance and calls the artifact implementation. A repository search found no direct method-call consumers of either boolean hook; no post-retirement caller was established.

Other nearby `PluginAppDelegate` consumers exist in documentless and picker Rust tests and registration tests; their compilation under the changed contract remains unverified. Snapshot `de94ea921084` was not independently inspected. No build was run.

## Focused Checks

- Framework notices: `repo test-file` 5/5 pass on remote snapshot.
- Sourcing dev route: `repo test-file` remote snapshot 2/3 (generated projection omitted sourcing `devContribution`); live-tree `repo tools exec bun -- test ./✏️s/🔌️plugins/🪵️sourcing/🧪️tests/🧭️dev-route/🟦️.ts` 3/3 pass. Snapshot-generated catalog differs from live projection; no wiring fix established.
- Window action panel: `repo test-file` timed out at its 15-second budget and the test file changed during the run. Live fallback under `repo capacity run --memory=768 --cpu=1`, pinned Bun, the React Vitest config and `SEMIO_TEST_LEVEL=long` passed 29/29 in 27.99 seconds.
- Key-chain: coordinator reports managed local fallback 3/3 pass.

The coordination plan handoff is the newest ticket Markdown. Its build 17 results are historical; no newer peer verification report was found in the ticket at audit time.

## Host and journeys

At inspection, `lsof -nP -iTCP:6081` returned no listener, but processes 97932 (`repo run @semio-tech/framework-os-dev:serve-sourcing-react-prototype`) and 98061/98099 (`repo tools exec bun -- .../serve-sourcing-native.ts`) were active. The host may be starting: coordinate with its owner before any restart; do not kill processes by broad pattern. The plan says HMR is off, so the clipboard TS fix requires a fresh host. On the fresh host, run the ticket `journey-surfaces.ts` with `STEPS="moved commands"`, `journey-editing.ts` with `STEPS=clipboard`, then `journey-operations.ts` three times in each language, under `repo capacity run` as in `run-all-journeys.sh`. Full sequential en/de run: ticket `run-all-journeys.sh` (history grant defaults to 4096 MB). Current handoff records core 34/34, history 120/120, collaboration 8/8; surfaces 81/82 (Save File), editing 50/52 (clipboard), operations 12/14 before TS fix and one en race. Build 18 is needed after Rust changes, followed by all journeys against the freshly staged build.

## Final sweep

- wgpu: shared reveal timeline laws 5/5, config laws 15/15, React counterpart 5/5; contracts and shell settings compilation/tests were queued and last reported interrupted by a shared target deletion, with no confirmed final result. Run managed `repo cargo --store=shared --configuration=prototype -- test -p semio-renderer-wgpu-contracts --lib only_an_operation -- --test-threads=1` from the wgpu contracts Rust package; similarly test `semio-renderer-wgpu-shell-tests-chrome-5 --lib settings_general_layout_tests` from its Rust package. The old `wgpu-reveal-shell.sh` sets an unmanaged target and invokes cargo directly; use the repo cargo ingress instead. Compile and rebuild the wgpu wasm for both reveal delay and history-focus changes.
- FEM component: rebuild its component and refresh descriptor; stale clipboard rows remain unverified. Locate its current project target via `repo show projects` / `repo show project` rather than inferring a target.
- settle users: report `settle-helper-users-2026-11-30.md` records 1 of 117 packages attempted, that one fails to compile from API drift; 116 unrun, transitive helper users excluded. Runner was explicitly paused pending coordinator clearance. Its generated package list may be ephemeral; reconstruct if missing. The first failure needs fixing before its test results can be judged.
- store-slot: three tests still unrun; repeated attempts failed on memory or disk, with no backtrace. Use managed cargo ingress with `RUST_BACKTRACE=1`, package `semio-s-artifact-sourcing-curation-editor-tests`, target `editor_store_slot`, single test thread; investigate a failure before claiming a fix.
- os-hub real two-user presence remains open; `serve-sourcing-relay.sh` documents target `os-hub:local-hub-owner`, ports 8789 and 6083. Build via managed lane, then exercise en/de presence including relay interruption.

The original plan also requires atomic Restock cancellation before publish, an already-finished notice, and rebuilt Rust clipboard refusal codes. Remove ticket generated output and close the ticket only after the remaining checks pass.

## Save File Investigation

The unsuffixed `actor-document-port.retired` originates in `🏪️store/👷️worker/🧷️actor-reservation/📤️turn-effects/🟦️.ts:144`: binding is null or its send refuses. The PluginRuntime error carries a route and send-refusal suffix, so an exact unsuffixed message points to the worker path and does not establish a cancellation-lane regression. `📬️document-backbone/🟦️.ts` fences sends by current reservation and lease; `♻️guest-retirement/🟦️.ts` clears ownership and retires the binding. Distinguish binding absence and `sendRefusal()` on reproduction; add a focused test interleaving Save File backbone effects with reservation retirement and asserting sends for the live owner are admitted. Exact cause remains unproven.
