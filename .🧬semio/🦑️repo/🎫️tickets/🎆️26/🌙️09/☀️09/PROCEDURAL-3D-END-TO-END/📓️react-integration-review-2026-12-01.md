# React Integration Review, 2026-12-01

The latest progress and React journey reports on this replica are dated November 30 and November 29 respectively; no December reports were present. The mounted journey remained blocked by an initial preview stall, and the viewer role result was contradictory between the journey note and captured results. The source contains the reported role-switch notice and Alt-key corrections, but their mounted verification requires the fresh browser run.

The mesh-law continuation records an unverified one-page contributions dispatch failure. The current editor and viewer each register a dedicated contributions job factory with a raw wire bound derived from `COMMAND_MAXIMUM_BYTES`; the application-level fixture also tests paged contributions. The earlier failure needs a current run and trace before attributing it to a factory.

The application ships nine registered examples according to the editor command-surface law. Earlier browser geometry evidence covered all nine in isolated or diagnostic workers, not through the full mounted journey.

## Installed Requester

The installed React requester has core SHA-256 `0054c2914f608495e6c18da1cf2b19839afe5a3ea61e4ee27bf101d21f0b54f1`, matching the November 29 journey. Its native compiler evidence records hashes different from the current `preview-geometry`, `tick-and-resolve`, and reactor `more-work-sources-and-tracing` sources. Those are the November 30 baseline-retention and pool-fairness fixes, so the current mounted replay cannot verify those changes. The editor contributions route hash matches its compiler evidence.

Both editor and viewer contributions jobs register the current page before attempting session invalidation. If invalidation is not admitted, the job returns pending and retries registration of that same page; an intermediate page can then be rejected out of order. This needs a bounded-turn regression and fix independent of the stale-requester finding.

## Contributions Retry Fix and Verification

Editor and viewer retain the registration phase across a pending invalidation; `consumed` is reset on pending so the scheduler can poll the same work again. The defect is independent of, and not proven to cause, the current preview stall. The neutral fixture `[ ]` is split into three pages; the regression retries page 1 and verifies the prefix remains assembled, then resets the test assembly without changing installed extensions.

A small standalone Rust harness compiled with the pinned compiler used the exact current Flow assembler and exact editor registration helper (the viewer helper is byte-identical), with a stub final consumer. Its red case rejected duplicate page 1 with `flow.contributions-page-out-of-order`; its guarded case assembled the fixture. Python `json` independently parsed the fixture as an empty array. `git diff --check` passed for the generation3d tree. Full editor/viewer crate tests and rustfmt remain unrun: the managed Rust route queued for a 3.5 GiB capacity grant under memory pressure.

Changed paths, relative to the repository root:

- `✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🤝️bounded-proofs-and-contributions-route/🦀️.rs`
- `✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🪟️artifact-editor-impl/🦀️.rs`
- `✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d/🏅️standards/🔖️1/🪆️subsets/✳️any/👁️viewer/🎨️contributions-and-example-routes/🦀️.rs`
- `✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d/🏅️standards/🔖️1/🪆️subsets/✳️any/👁️viewer/🔭️viewer-and-interaction-topology/🦀️.rs`
- `✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d/🧪️tests/🔣️contributions-retry.json`

## React Candidate Capture, 04:08 UTC

The candidate boot snapshot at +17.7 seconds shows `flow.extension-not-contributed` for BRep and reports `debug.meshesLen=2` and `debug.instancesLen=2`. These fields are byte lengths of the JSON strings in `🧵️preview-eval/📈️status-json/🦀️.rs`, not counts. The captured DOM explicitly contains `data-meshes-json="[]"` and `data-instances-json="[]"`; `🌐️World3dHost/🟦️.tsx` attaches the scene fields directly, so this capture does not show two meshes dropped by React.

The probe stopped as soon as the shell and windows settled despite a 90-second maximum, so its status does not establish that the contribution push completed or failed. At +19.98 seconds its console reports `setContributions` held the lane for five seconds at `offering ingress page 105/105`. ShellHost `🔁️contributions-refresh/🟦️.ts` forms a single application command with `page=0,pageCount=1`; PluginRuntime `🚚️handle-turn-drive/🟦️.ts` splits its encoded command into transport ingress pages. Therefore 105/105 is a transport shard number, not an application-level contributions page. The separate repeated nonzero application-page fix has not been shown to cause this boot result. The failed network record is an aborted procedural descriptor request; that alone does not establish an extension load failure. The ongoing longer journey is needed to determine whether the registry installs, preview invalidation is rearmed, and geometry arrives.

## Cold Candidate Effect Handoff

The continuation diagnostic records only effect counts; the empty shell `requestedEffects` list does not imply the effects disappeared. `PluginRuntime/🚚️handle-turn-drive` collects each turn, and `🔁️turn-settle/📥️acknowledged` retains effect-bearing turns. `settleAcknowledgedPluginTurns` passes typed-result effects to their owner and folds remaining effects. `routeHostEffects` consumes `spawn-job` and `cancel-job` as host work and routes backbone messages directly, so these do not enter shell `requestedEffects`. The trace did not record tags and cannot classify the two observed effects.

The cold run confirms the actual extension round trip: Math evaluate request 1 began at +97.892 seconds, answered at +104.713, was delivered at +116.932, and a new Edit `flowEvalTick` entered at +116.938. Request 2 began at +193.044 and answered at +194.714. The path works for these deliveries but is slow; absent request bodies, the trace does not show whether request 2 repeats the same node. No transport loss is established by the current evidence.

## Direct Requester Layout Panic

The optimized direct actor probe panicked in a `setActiveExample` poll with `OrderedMap<WidgetLayout> len=7`. The actor had already reported `more-work` at the open frontier, and polling also advances background actor work; the unsymbolized backtrace does not identify which owner dropped the layout. The direct harness had not yet applied an emitted host `LoadDocument` effect, so it does not demonstrate a failure in the later host-side load.

Current editor `Generation3dPreviewCommandWork` invokes `set_active_example::emit`; the latter parses the authored target, encodes the pack, then explicitly calls `target.retire_cold()`, which delegates to `FlowHostSnapshot::retire_cold()`. `unserved_kinds` reads the existing snapshot without cloning it. Those observations do not identify a safe minimal code correction. The candidate compiler evidence has no source witnesses and its original dfda77 snapshot has been replaced, so live-source equality or a subsequent fix is not established.

The existing `set_active_example_publishes_hex_column` native law (`✏️s/🧑‍💻dev/🧩️composition/🧪️tests/🧊️generation3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️fold-contract/🦀️.rs`) exercises real retained dispatch and settlement. A focused direct `emit` with the same example can localize temporary creation/encoding; a no-command actor-poll control can establish whether background boot alone triggers the panic. A prior similar load failure came from moving `ParsedDocumentText.envelope` without retiring its projection; currently identified plugin load sites use `into_envelope()`. No production edits or test builds were made.

## Tessellation Request Contract, 2026-12-02

The optimized browser reached BRep tessellation and both requests were refused as containing an undeclared member. The current retained decoder requires exactly `handle`, `tolerance`, `nodeHash`, `windowId`, and `windowKindId`; its `Session::tessellate_step` receives the host `StepContext`, and does not consume request-level `budget` or `wallMicros`. The preview sender emitted both extra fields. Removed them and their unused constants from `🧵️preview-eval/🧊️preview-geometry/🦀️.rs`.

Added `🧵️preview-eval/🧪️tests/🧫️fixtures/📐️tessellation-request.json` and its `.test.ts` contract check. Before the edit an independent Python check failed naming exactly `budget` and `wallMicros`; after the edit it found the sender, retained decoder, and fixture have identical five-member sets. Python parsed the fixture `nodeHash` as the exact maximum u64; Bun independently checked the sender keys and resolved the test source path. These are source-contract checks, not a compiled end-to-end wire test. `repo test-file` remained at snapshot capture and was cancelled to avoid competing with the requester build; `repo tools exec --light git -- diff --check` failed with an IPC response error. No Rust build was queued.

## Tessellation Failure Status, 2026-12-02

The retained receiver discards replies whose hash no longer owns a pending request. A valid pending fault folds `Failed` into the progress ledger and clears the pending row; nonfault replies use the completed receiver. Current-tolerance filtering excludes stale failures, and the sender avoids resubmitting a known failed hash. The captured trace does not prove which of those states held after its faults.

The status aggregation did have an independent deterministic defect: each non-complete row overwrote the prior phase, so a later active or idle row could hide a failure, and the fallback for zero-unit pending work could also replace it with `samplingEdges`. Failure now takes precedence over nonfailure rows and the pending fallback; cancellation and stale filtering remain unchanged. The status exposes a failed phase but does not carry the original tessellation fault details; the latter is separate and remains unaddressed.

Added the neutral six-case `🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🖥️host/🧪️tests/🧫️fixtures/⏱️cold-preview/📐️phase-precedence.json` and `tessellation_failure_is_not_masked_by_other_progress` in `🧪️tests/🔬️unit/🧰️fixture-session-operators-and-registry-host/🦀️.rs`. Independent Python aggregation reproduced two red order cases under the prior policy and confirmed all six fixture expectations under failure precedence; native test is not compiled. `repo limits` reported no warning. A lightweight recursive traversal of explicit production `#[path]` declarations measured 261174 bytes, provisionally 970 below 262144; source admission itself remains unrun.
