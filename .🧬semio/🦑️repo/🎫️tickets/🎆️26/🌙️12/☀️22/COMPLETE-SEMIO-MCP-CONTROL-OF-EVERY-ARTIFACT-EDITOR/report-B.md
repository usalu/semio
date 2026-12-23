# Owner B — `view_get` / `view_apply`

Status: implemented; nothing compiled or run by owner B (see "Tests").

`MCP/` = `🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp`

## What it does

- `view_get(artifactRef, locale, terminology?, facets?, cursor?, limit?, verbQuery?)`: the view session of the open editor (view model, active window, mode, tool, utility, roster), a paged `verbs` facet with every action and command the app declares (audience, localized title, argument schema), and selection / config / window configs / draft inside `untrusted`.
- `view_apply(artifactRef, locale, mode?, tool?, utility?, window?, verbId?, input?, …)`: host-owned changes go to the session view; a declared verb runs through `ActionAdapter::invoke` with an all-audience catalog (same policy, approval, transaction, undo, audit); framework view/shell/interaction verbs run statefully in the guest; history and clipboard-mutating verbs are refused.
- `action_invoke` of a view-only action no longer fails: after the same approval gate it runs in the view session.
- A verb that changes document and view state together takes effect whole: document and owned-child operations go into the transaction, the previewed config and draft operations are held by the channel and applied with `AppCommand::ApplyViewOps` right after the commit. A refused apply undoes the commit.
- The draft facet of `view_get` is read with `AppCommand::ReadDraft`.
- A stateful run can no longer change a document outside its transaction: the preview answers `interactive-job.agent-lane-view-only` only when the verb has no document operation and every uncarried lane is view state (`AGENT_LANE_VIEW_LANES`). Anything else stays the typed refusal `interactive-job.agent-lane-uncarried`.
- The default catalog stays agent-only, so agent search is not flooded; input and chrome verbs are discovered through `view_get`'s `verbs`, each labelled with its audience.

## Files

- New: `MCP/🎥️view/🦀️.rs`, `MCP/🎥️view/🪟️session/🦀️.rs`, `MCP/🎥️view/🧪️tests/{🔬️quick/🦀️.rs,🧫️fixtures/view-session.json}`
- New: `MCP/🔀️dispatch/🔌️channel-port/🎥️view/🦀️.rs`, `MCP/🏠️workspace/📨️plugin-artifact-channel/🎥️view-session/🦀️.rs`, `MCP/🧬️schema/🎥️view-tool-schemas/🦀️.rs`, `MCP/🏠️workspace/🧪️tests/🧫️fixtures/view-lane-split.json`
- Changed: channel port, shell channel, action dispatch, routing channel, plugin artifact channel (record, constructor, exchange turns, agent ops, app frames), capability declarations, core capabilities, schema registry and catalog, gateway-tools lib and `Cargo.toml`, `MCP/🦀️.rs` (tool list and registry), end-to-end tool census, headless-agent test.

## Guest channel (version 26)

New commands `ReadDraft` (tag 49) and `ApplyViewOps` (tag 50): command enum, flat and paged codecs, runtime arms, `PluginApp::{draft_pack, apply_view_ops}`, TypeScript twin, pins and fixtures. Every staged guest component must be rebuilt: hosts refuse a version 25 guest (`plugin.channel-mismatch`).

Also changed: `🔌️plugin/👷️job/🦀️.rs` (verdict `ViewOnly`, `AgentLanePublication::document_ops`), fixture `🤖️agent-lane-carriage.json` and both its readers.

## Second pass (open items closed in code, none compiled)

- Selection and notices beside document operations: the previewing guest keeps the non-byte lanes (window config, interaction writes and dispatched interaction verbs, presence, transient, window transient; at most 8 previews) under a ticket. The preview answers `notices`, `selectionChanges`, `heldViewLanes`; `ApplyViewOps.held` applies them after the commit (`view-lanes.expired` / `view-lanes.refused` otherwise). Notices also come back as `notice: …` warnings in the invocation report.
- A verb changing the document together with window config, presence or transient state now runs (same ticket). Dialogs and other lanes outside `AGENT_LANE_HELD_LANES` are still refused typed.
- A saga takes one view-only member (a second is refused `INPUT_INVALID`). It runs last, after every document member committed, and never on rollback; if it fails, the committed members are undone. So a failed saga leaves no view change behind. Capturing and restoring the lanes was not built: no guest command restores draft, window config, selection or presence (`LoadConfig` covers config only, `LoadWindowConfig` refuses input it did not stage).
- Found and closed: `transaction_commit` never asked for approval, so a saga could commit a destructive action unapproved. `transaction_begin` now refuses approval-gated members with `APPROVAL_REQUIRED`.
- With a shell attached, `view_get` / `view_apply` act on the live session over the shell bridge and report `session: "attached"` (else `"headless"`); `instanceId` picks among several. Declared verbs of a delegated agent run headless, so authorship stays the agent's.
- Read-only hub viewers: `view_get` reads are not edit-authoring (`authors_edit`, tested); guest runs stay refused, view-only ones included.
- New real-exchange test for `ReadDraft` and `ApplyViewOps` in `…/📦️document-archive-commands/🧪️tests/🪪️documentless/🦀️.rs` (held = 0 and an unknown ticket; no test applies a real held ticket through a guest).

Files added or changed in this pass: `MCP/🎥️view/🐚️live/🦀️.rs` (new), `MCP/🎥️view/🦀️.rs`, `MCP/🐚️channel/`, `MCP/🔀️dispatch/{🦀️.rs,🔌️channel-port,🧪️tests}`, `MCP/🛡️policy/🦀️.rs` (`requires_approval` public), `MCP/🏠️workspace/{🔀️routing-and-shell-routed,🧩️artifact-app-frames,📨️plugin-artifact-channel,🧪️tests}`, view tool schemas, guest channel codecs, `🔌️plugin/{👷️job,🧵️instance,⚛️reactor,🧪️tests}`, TypeScript shell route (app channel, PluginRuntime handle, ShellHost agent-artifact-route, dock assembly, AgentBridge tests).

## Third pass

- Schema: the view command and `state` frames are in `🔨️modules/🤖️mcp/🐚️channel/🧬️schema`; the decoded commands and reply shapes in `agent-artifact-route/🧬️schema`, with `viewCommandCases` / `viewReplies` in its fixture and one test (NOT RUN).
- Saga admission fixture: `MCP/🔀️dispatch/🧪️tests/🧫️fixtures/saga-admission.json`, with tests for it and for a failing view run (NOT RUN).
- `view_apply`: a view verb that runs statefully (headless or attached) is now also checked for the principal's scopes and refused `APPROVAL_REQUIRED` if it needs approval.

### Approval in sagas

A prepared action could never be approved on its own: the approval is asked and consumed inside `action_invoke`, and `transaction_commit` never looked for one. So nothing that worked with an approval is lost. To run a gated action, call `action_invoke` with its prepared handle, outside the saga; it then has its own undo token and is not atomic with the saga. Actions the gateway auto-approves are still admitted.

### Approval audit (reported, other owners' files untouched)

- `view_apply`: declared verbs go through `action_invoke`'s gate; host changes (mode, tool, utility, window) touch no document.
- `history_apply` (A): checks scopes only and never calls `gate_approval`. `undo`, `redo`, `revertToCommand`, `checkoutCheckpoint` and `switchAlternative` change what the document shows without approval. They are event-sourced and reversible, and the capability is not declared destructive. `conflict_resolve` with `discard` has no gate either.
- `ui_command` (C): checks `ui.command.run`'s scopes only. With a shell attached, `resolveConflict` (accept or discard, on the real document), `unregisterLoadedPlugin` (uninstalls a plugin, `ShellHost/🪞️agent-shell-state/🟦️.ts`), `setMergePolicy` and `resetDock` run without approval. Uninstall and discard are destructive and should be gated or refused; this is open.

## Fourth pass: verbs that replace the whole document

**Verdict: undo does not bring the reset back. Owner C's destructive mark on `ui.example.setActive` stays.**

- `setActiveExample` and its siblings answer with `Effect::LoadDocument { pack, spr }`, where `spr` is `empty_document_spr`: a new document with an empty history. It is no edit: no mutation rows, no history row (`🌊️flow/…/🎨️set-active-example/🦀️.rs`, `load_document_effect`; the framework's catalogue route `dispatch_catalogue_example` in `🔌️plugin/🧵️instance/🧷️command-routes/📥️staging/🧊️reserved-routes/🦀️.rs`). Read from guest code, not run.
- Headless `action_invoke` / `view_apply`: not reachable. The agent-lane preview refuses it (`interactive-job.agent-lane-uncarried`, "a whole-document replacement").
- Attached shell: reachable, because the shell dispatches the verb live on commit. There the capability's `effects.destructive` is the gate.

**What was ungated on that route**
- The central rule (`effective_policy`, `MCP/🗂️catalog/🔍️catalog-audit`) applied the replacement lexicon to `Mutation` verbs only. It now applies to every kind but `Shell` (`document_replacement`), and names `openDocument`, `importSnapshot*`, `importProgram`, `importCadFile`, `importMeshFile`, `stockFromCatalogue` besides the earlier ones. Fixture `📄️document-replacing-verbs.json` and one test (NOT RUN).
- Declarations: `importCadFile` (cad) and `stockFromCatalogue` (sourcing) now call `action_destructive`; the framework's `importArtifactDocument` definition is now `.destructive()`.
- Already declared by their plugins: the other roster verbs found (`edit` of block 2d/3d/5d, `loadDocumentJson`, `openDocument`, `importProgram`, `importRegistersCsv`, `importSnapshotJson`, `replaceSnapshotJson`, `importMeshFile`, `resetRule` by name, and the view-kind `setActiveExample`s).

**Limits**
- The rule goes by verb id and declaration. A new verb that loads a document under another name is not caught; nothing checks a verb's emitted effects against its declaration. A conformance test that runs each declared verb and requires `destructive` wherever it emits `LoadDocument` would close that.
- Staged descriptors are older than the two plugin declarations and the framework one; the two plugin verbs are covered by the lexicon anyway, `importArtifactDocument` (a shell verb) only after descriptors are rebuilt.

## Tests

NOT RUN. To run (from the repo root, `repo cargo --store=shared --configuration=prototype --`):

1. `check --keep-going --tests -p semio-plugin -p semio-plugin-tests-12 -p semio-plugin-tests-12-2 -p semio-os-channel-tests -p semio-os-mcp-shell-channel -p semio-os-mcp-workspace -p semio-os-mcp-tools-gateway -p semio-os-mcp-frame-projection -p semio-os-mcp-dispatch -p semio-os-mcp-routing -p semio-os-mcp`
2. `test -p semio-os-channel-tests`
3. `test -p semio-plugin-tests-12 agent_lane`
4. `test -p semio-plugin-tests-12-2 draft_read_and_view_lane`
5. `test -p semio-os-mcp-tools-gateway view`
6. `test -p semio-os-mcp-shell-channel`
7. `test -p semio-os-mcp-dispatch saga`
8. `test -p semio-os-mcp headless_agent` and `test -p semio-os-mcp read_only_hub_member` (workspace tests live in this crate)
9. `test -p semio-os-mcp` (whole crate, tool census included)
10. `repo run @semio-tech/framework-os-mcp-rs:schema-mirror`, then its check (the mirror is NOT regenerated)
11. TypeScript: app-channel codec tests (`🛍️products/💻️os/🧪️tests/🧾️app-channel-codec`), `🔌️plugin/🧪️tests/🤖️agent-lane-preview/🟦️.ts`, AgentBridge `🚏️artifact-routes`, agent-artifact-route tests, shell typecheck

12. `test -p semio-os-mcp-catalog`, `test -p semio-os-mcp-catalog document_replacing` and compile of the cad and sourcing editor crates and `semio-framework` manifest tests

## Not verified / open

- Nothing was compiled or run by owner B; the shared check log had no diagnostic in owner B's files, but its round started before the latest edits and it does not cover guest crates.
- The TypeScript shell changes are untested.
- No live run of `view_get` / `view_apply` against a real editor or shell.

## Fifth pass: replacements are gated by effect (NOTHING COMPILED OR RUN)

### Behaviour
- Headless: the guest preview now carries a sole `Effect::LoadDocument` (no document operation, at most held lanes beside it) as `output.replacement {pack, spr}`. The gateway turns it into `AppFrame::Replacement`; nothing is applied until a human approved. Declarations and `auto-approve readonly` do not matter; `auto-approve all` waives it like every approval.
- Binding: every approval of `action_invoke` / `view_apply` now counts only for the same capability, target instance and selector, input and (generic gate) operation counts. A replacement approval says `replacesDocument: true` and its text says, EN and DE, that document and history are lost and undo cannot restore them.
- Applying: the headless guest is reseeded from the replacement through the stepped archive load, then persisted. A refused load or persist leaves the stored document as before. Config and draft operations of the same run commit after it. No undo token.
- Attached React shell: `applyHostEffects` applies none of a batch with `loadDocument` when an unapproved agent run caused it (see Sixth pass), the route answers `approval.required` and keeps the plan; the gateway asks, sends `approveReplacement`, commits again.
- A saga refuses a replacing member (`APPROVAL_REQUIRED`).
- The name list `DOCUMENT_REPLACE_WORDS` / `document_replacement` of the catalog rule is removed with its fixture and test.

### No checkpoint keeps the old state
A document load replaces the whole envelope: snapshot, edit log, checkpoints and alternatives. A checkpoint made before it is discarded with the rest, so `checkoutCheckpoint` cannot return. The store has no operation that records a new whole snapshot as one event in the existing log. That would need a store-level mutation and is not in this change; both routes therefore say "cannot be restored".

### Open
- WGPU shell: its agent bridge answers only the read commands `pureCommand` and `readHistory`; it runs no verb for an agent, so there is nothing to gate there.
- View-session state (selection) and held view lanes of a replacing run are dropped with the reseed.
- `mediaIn` imports (parked load-document) are not verbs and were not changed.
- The new fixtures have no third-party oracle except the carriage fixture (AJV twin, extended).

### Commands to run (NOT RUN), prefix `repo cargo --store=shared --configuration=prototype --`
- `check --keep-going --tests` as in command 1, plus `-p semio-os-mcp-catalog -p semio-os-mcp-port`
- `test -p semio-plugin-tests-12 agent_lane`
- `test -p semio-os-mcp-dispatch` (whole crate: the approval binding changed)
- `test -p semio-os-mcp-catalog` and `test -p semio-os-mcp-port` (policy and channel-port modules)
- `test -p semio-os-mcp-workspace every_verb_that_replaces -- --ignored` after the plugin rebuild
- outside cargo: `bun test` of `🏛️ShellHost/🚧️agent-replacement-guard/🧪️tests/🟦️.test.ts` and `🌉️agent-artifact-route/🧪️tests/🟦️.test.ts`, `bun` on `🤖️agent-lane-preview/🟦️.ts`, shell typecheck
- plugin components must be rebuilt (guest change)

## Sixth pass (NOTHING COMPILED OR RUN; no `bun` on PATH here either)

### Late replacements
- Yes, a `LoadDocument` can arrive after the route returned: typed-operation completions (`📡️operation-subscriptions`, three callbacks), operation-origin effects from a later handle turn, and the response to a file picked in a dialog.
- `🚧️agent-replacement-guard` now follows the cause, not the call: the agent dispatch marks its input sequence, follow-up inputs inherit it through `causedBy`, typed operations are recorded against it, and completions are re-attributed. A person's own input is never marked. A file picked in a dialog that an agent run opened counts as agent-caused and is held back. A held replacement shows an EN/DE notice. The attribution tables keep the last 512 entries.

### One prompt
- Headless: unchanged, the preview already runs before the only prompt.
- Attached React shell: for a declared-destructive action or app command the route now previews on the live instance (`PureCommand`) before it answers. If the run replaces the document, the gateway skips the general prompt and asks only the replacement prompt, then sends `approveReplacement` before the commit.
- Falls back to two prompts when the preview fails, and for destructive mode or plugin commands, which are not previewed. An undeclared replacing run already asked only once.

### Conformance test and declarations
- The test now opens every editor app of every registered plugin and prints how many opened, how many verbs were previewed and how many not.
- Added `destructive` to `importProgram` and `importRegistersCsv` (`🏛️architect` program editor). The source scan found the other verbs that load a document already declared, `setActiveExample` included.
- Not declared on purpose: the stdio editors' snapshot edit with `ReplaceSource` replaces the document only for that argument. Declaring it would make every cell edit ask. The effect gate covers it. The scan is a text scan; only the conformance run proves it.

### Hub-shared documents
- The refusal is `document.hub-replacement` → `PRECONDITION_FAILED` with an EN/DE remedy (local workspace, or the individual edit actions).
- The remedy does not name the attached shell: I could not show that a shell load of a hub-shared document reaches the hub rather than only the local copy.
- In the headless route the human is still asked before this refusal.

### Additional files
`🔌️PluginRuntime/{🔗️channel-adapter,🧷️handle-contract}/🟦️.ts`, `🔨️modules/🧾️app-channel/{🟦️.ts,🪪️document-reads/🟦️.ts}`, `🏛️ShellHost/{🖱️shell-actions/🟦️.ts,🖱️shell-actions/🧭️input-funnel/🚀️program-dispatch/🟦️.ts,⚡️host-effects/📡️operation-subscriptions/🟦️.ts}`.

### Open
- No Rust test and no TS test covers the shell preview path end to end; the route now imports `📨️window-invocation`, so `agent-artifact-route` tests may need their module graph checked.
- The wiring of the guard into `onAction` and the subscriptions has no test; only the guard module has one.
- The owner A / `ts.py` warning: checked `🤖️mcp/🐚️channel/🟦️.ts`, the codec and the route, no duplicated or missing cases of mine.

### Commands to run (NOT RUN)
The list above, plus `test -p semio-os-mcp-dispatch` again (fixture has two new cases, one new test), `check -p semio-s-artifact-architect-program` or whatever crate name the architect editor has, shell typecheck and the app-channel tests.

## Seventh pass: a reply never claims more than is known (NOTHING COMPILED; NO TEST RAN)

### What an agent hears
- The shell marks a commit `followUp` while the run is still open: a typed operation not settled, a file dialog unanswered, or a replacement the preview announced that has not arrived. `completion-unconfirmed` with open work now answers committed, not refused.
- The report of `action_invoke` / `view_apply` then carries `jobId`, a session job handle for `job_get`. Its result is `{outcome: applied | approval-required | refused}`; `approval-required` carries `approvalHandle` and `expiresAtMs`. The outcome is read from the shell when the job is read (`readDecodedState {followUp}`), so no thread polls.
- An unanswered approval, or a run nobody finishes, ends `refused` (`approval-expired` / `no-answer`) after the approval life of 10 minutes. The shell shows an EN/DE notice when a held run expires.
- After approval the agent invokes the same verb and input with `approvalHandle`: the verb runs again. A held replacement is dropped, never applied later. An approval handle already counted once (the policy revokes it), and an approved run now applies at most one replacement.
- Headless has no late path: the preview result is applied before the reply. Single use and expiry are the same.

### Wiring
- `issueShellInputV1` (guard module) issues an input and records its cause; `useShellActions.onAction` and owner C's end-to-end test both use it.

### Tests added
- `🔀️dispatch/🧪️tests/🧫️fixtures/follow-up.json` + `an_open_run_is_a_job_that_ends_with_what_happened`; the replacement fixture test now also checks that one approval runs once.
- `🚧️agent-replacement-guard/🧪️tests/🧫️fixtures/🧵️follow-up.json` + cases in `🟦️.test.ts`; the end-to-end test's late case now asserts `followUp`, `running`, then `held`.
- No third-party oracle for either follow-up fixture.

### Test run
`repo test-file` on the guard test was cancelled by the host memory warden while the runner was still sealing its snapshot (8459 MB against a 2048 MB grant, exit 130). The test itself never started. Not retried under that pressure.

### Open
- A replacement that arrives after its operation settled, without the preview having announced it (undeclared verb), is still held with a notice to the person, but the agent already heard committed. The shell cannot know at reply time that it will come.
- The preview announcement is kept by plan text; two identical prepared plans share it.
- `🧬️schema/🔣️.json` and `🟦️.ts` (MCP) need regeneration for `InvocationReport.jobId`.
- `JobRegistry::begin_polled` and the `job_get` route for follow-up handles have no test of their own.

### Additional files
`MCP/🧬️schema/📋️reports/🦀️.rs`, `MCP/🖥️ui/{🦀️.rs,📋️job-registry/🦀️.rs}`, `MCP/🐚️channel/🦀️.rs` and its quick test, `MCP/🏠️workspace/{🤝️hub-relay/🦀️.rs,🧩️artifact-app-frames/🦀️.rs}`, two report-literal tests (`🎫️handles`, `🧬️schema`), `🔨️modules/🤖️mcp/🐚️channel/{🟦️.ts,🧬️schema/🔣️.json}`.

### Commands (NOT RUN)
The earlier list, plus `check --tests` of `semio-os-mcp-tools-gateway`, `semio-os-mcp-wire` (job registry) and `semio-os-mcp-foundation`; `repo test-file` on the two guard tests and `🌉️agent-artifact-route/🧪️tests/🟦️.test.ts`.

## Eighth pass: exact editor-owner selection

`InstalledArtifactKind` carries `dialect` and `activation_conflict`; `HeadlessWorkspace::installed_kinds_with_activation(descriptors, activations)` is new and `installed_kinds_of` is it without activations. Discovery (`installed_artifact_kinds`) feeds it the registry's `on-artifact-kind:` events for a folder and the verified descriptors' `OnArtifactKind` events for a hub.

Rule, derived from the fixtures:

- A query is an exact schema, artifact kind, dialect `kind@standard/subset` or app id. Two `(plugin, app)` owners, or one in conflict, is `PreconditionFailed`.
- A host's editor is dropped only when another plugin alone claims the dialect kind, the host depends on it and hosts one of its kinds (also claimed only by it), and that plugin's descriptor activates on that kind, ships the same editor app and declares it.
- Any other claim by another plugin, on the dialect kind or on a hosted kind the app declares, is a conflict.
- An owner history selects by schema and, when it records one, by exact dialect. `bind_folder_session_document` now uses this too.

Roster check (`🗑️generated/B/roster.py`, a Python model of the same rule over the committed descriptors and catalog, not the Rust code): all 100 kinds find their editors and all 153 editor app ids resolve to one owner. 85 kinds resolve by bare kind id (2 of them, sourcing curation and process 3d, were ambiguous before). 15 are ambiguous by bare kind id, as they were before, because one plugin ships several dialect editors; ask by dialect or app id: `s.stdio.` docx, dwg, gif, ifc, jpg, json, pdf, pptx, semio, step, svg, tiff, xlsx, xml, zip.

`sh native-cargo.sh check --offline --jobs 5 --tests -p semio-os-mcp` passes, which is the first time the earlier passes' Rust was compiled. It does not build the workspace crate's unit tests; those are `-p semio-os-mcp-workspace`.

## Ninth pass: the faults of the first real test run

1. **Dropped view models.** `OwnedViewModel` (channel port, `🎥️view/🦀️.rs`) is now the only form in which the gateway keeps a `ViewModel`: it retires both ordered maps on drop. The port no longer re-exports the bare type. `PureCommandRequest` borrows a clone that is taken back after encoding. New law `a_view_with_utilities_survives_cloning_replacement_refusal_and_deferred_runs` with fixture `🔀️dispatch/🧪️tests/🧫️fixtures/owned-view.json`.
2. **View tool shapes.** The test data carry `session`; the default-view law decodes into the owning type.
3. **`view.apply` writes.** It declares `view:{self}`, `config:{self}`, `artifact:{self}`. `view.get` declares none. Its approval mode is unchanged and it is not destructive, so `requires_approval` stays false for it.
4. **`preview.deferred`.** Sent for a capability without preview, and added to the preview schema.
5. **Owner on addressed commands.** The sender is right: the wgpu shell refuses a `pureCommand` or `readHistory` without `ownerPluginId`/`ownerWindowId` and reads `ownerArtifactRef`; the TypeScript decoder checks the first two on `pureCommand`. The fixture row addressed by window now states `requestOwner`; a caller that addresses an instance or artifact only sends no owner, which the wgpu shell refuses for `pureCommand` and `readHistory`: open. The TypeScript shell neither checks the owner on reads nor reads `ownerArtifactRef`: open.

### Test results (supersedes the "nothing compiled" notes above for the Rust code of the MCP crates)

- Own run, 2026-12-22: `dispatch` 59/59, `port` 3/3, `schema` 3/3, `capabilities` 43/46 (the three `search_long` laws fail on plugin declarations), `shell-channel` 22/23 before the fixture fix.
- Coordinator's shared runs `native-17`/`native-18`: all owner-selection laws in `workspace_quick`, `view_quick`, `ui_quick`, `shell-channel` 23/23 and `tools-gateway` 93/93 pass.
- `authenticated_hub_discovery_uses_retained_selection_and_never_installed_fallback` failed (25 against channel version 26, my bump). Both builders in `🔗️remote/🧪️tests/🔬️unit/🦀️.rs` now stamp `CHANNEL_VERSION`. NOT RE-RUN.
- Also failing and not mine: `past_reads_report_progress_and_stop_when_cancelled` (artifact store retirement authority saturated in a history edit).
- The channel bump to 26 left pins at 25 outside the MCP crates (about 30 fixtures and schemas, several bound to digests, among them `📇️directory/…/🔏️document-execution-target-lease-v1`): open, `🧑‍💻dev/🔖️channel-version` is the census for them.

## Tenth pass: commands without a window, version pins

### Owner of owner-bound calls
- Rule (`🐚️channel/🦀️.rs`, `resolve_owner_window`): a named window (`target.windowId` or the caller context) must belong to the instance; otherwise, among the windows of the capability's window kind (all of them when none is known to be of that kind): the focused one, else the first mounted one, else the first listed. No window, or a foreign named window, is refused in English and German.
- `pureCommand`, `readHistory`, `readArtifact`, `readLocalInteraction` always carry `ownerPluginId`, `ownerWindowId`, `ownerArtifactRef`.
- Both shells require all three and check them against the live instance (TypeScript `agent-artifact-route`, wgpu `AgentBridge` + frame pumps). The TypeScript shell now also checks reads.
- The wgpu shell published no `Instances` frame, so the gateway could not resolve any instance there. It now publishes its open sessions (with a known document identity) and their windows.
- Shared corpus: `🌉️mcp/🧪️tests/🪪️owner/🔣️.json` (gateway, wgpu bridge, TypeScript route; AJV as oracle in TypeScript).
- wgpu shell still answers only `readLocalInteraction`, `pureCommand`, `readHistory` (no `readArtifact`), as before.

### Channel version 26
- Census (`🧑‍💻dev/🔖️channel-version`): `pin 26 findings 0`. Previously unregistered files are now registered.
- Plain literals: written by the census generator; unregistered test files by hand.
- Derived values recomputed with the owning encoder: bootstrap `generationId` (`trustedBootstrapProfileEncoding`), document-open catalog encoding and generation (`documentOpenCatalogEncoding`), frozen GIS binding digest (and the two fixtures quoting it), lease `descriptorHex` and descriptor SHA-256, host fixture descriptor pair, compiled-dependency descriptor Pack bytes.
- The hostile "future" version in `catalog-publication` moved from 26 to 27.
- Untouched on purpose: component descriptors `**/🧩️component/🔣️.json` under `🌎️hub/🧩️compositions` and `✏️s/🔌️plugins` (the plugin rebuild regenerates them; the census excludes them).

### Failures seen that are not from these changes
- `commit-witness` transport, escrow and control tests fail (more of them with pin 25 than with 26).
- `operation-completion.test.ts`: the parser accepts an extra `revision` key.
- Hub provers that import `@semio-tech/s-dev-catalog-ts/generated/plugins` cannot load: the module is absent in this tree.

### State at hand-over (Cargo builds are now run centrally by the coordinator)
- Rust, not re-run after the last edits: `semio-os-mcp-shell-channel` had 23 pass, 1 fail (`a_command_waits_a_bounded_time_…`: its late instance had no window, which the new rule refuses; the test now gives it one). `semio-renderer-wgpu-agent-elements`, `semio-renderer-wgpu-shell-frame-pumps`, `semio-os-mcp-tools-gateway` and `semio-os-mcp` tests were not run by me. The `media_slots` error in `native-21-check.log` is gone from the manifest (dependencies added at 12:17).
- TypeScript: route, child-head, target, replacement-guard, lease and the updated version-pin tests pass, except those listed under failures. Also failing: `execution-lease/capability.test.ts` (`schema must be object or boolean`), and the hub `source-cut` and mixed `publication` tests, which cannot load `@semio-tech/gis-gismap-js/inference/schema`.

## Eleventh pass: request coverage of both shells

Generated from the sources (gateway encoder, TypeScript route, wgpu bridge queue and artifact route):

| Request | TypeScript shell | wgpu shell (native) |
|---|---|---|
| `approveReplacement` | yes | yes |
| `cancel` | yes | yes |
| `exportMedia` | yes | yes |
| `frameworkHistory` | yes | yes |
| `historyVerb` | yes | yes |
| `pureCommand` | yes | yes |
| `readArtifact` | yes | yes |
| `readChildHeads` | yes | yes |
| `readConfigState` | yes | yes |
| `readConflictState` | yes | yes |
| `readDecodedState` | yes | yes |
| `readDraftState` | yes | yes |
| `readHistory` | yes | yes |
| `readHistoryPatch` | yes | yes |
| `readLocalInteraction` | yes | yes |
| `readSnapshotPack` | yes | yes |
| `readViewState` | yes | yes |
| `readWindowConfigState` | yes | yes |
| `resolveConflict` | yes | yes |
| `setMergePolicy` | yes | yes |
| `transactionCommit` | yes | yes |
| `transactionPrepare` | yes | yes |
| `transactionRedo` | yes | yes |
| `transactionRollback` | yes | yes |
| `transactionUndo` | yes | yes |
| `viewRun` | yes | yes |

Not sent to a shell: `infer` and `view` (the gateway refuses them itself). `replaceDocument` is encoded, but only a headless preview yields the replacement bytes it carries; a live run replaces through its own prepared plan and `approveReplacement`.

### wgpu route added now (not compiled, not run)
- `🌉️ProgramBridge/🎯️targets/🧊️wgpu/📖️reads.rs`: guest reads, conflict and merge-policy writes, bounded cancellable media export, document-identity check around reads.
- `🐚️Shell/…/🚰️frame-pumps/🌉️agent-artifact-route/🦀️.rs` (new): view state, view runs, history verbs and framework history, deferred plan prepare/commit/rollback/approve, undo, redo.
- Mutations follow the TypeScript contract: `pureCommand` returns a deferred plan, `transactionCommit` runs it on the shell's own action lane. A replacement needs `approveReplacement`; commit previews again, so the announcement cannot be skipped.
- Shared corpus `🌉️mcp/🧪️tests/📖️shell-reads/🔣️.json` (TypeScript: passes; Rust: not run).

### Differences closed (thirteenth pass)
| Difference | Now | Shared cases (`🌉️mcp/🧪️tests/📖️shell-reads/🔣️.json`) |
|---|---|---|
| wgpu commit carried no `output`/`followUp` | the run is recorded after the guest turn (actions and commands); `output` also on `viewRun` with a capability; `readDecodedState {followUp}` answers running, applied or refused | `commits` (TypeScript route test and Rust bridge-state test) |
| mode switch: primary only (wgpu); addressed instance ignored (TypeScript) | both shells switch the addressed instance; an unfocused one keeps the focused arrangement | `modes` (same two tests) |
| wasm wgpu answered no artifact command | one route and one `gateway_call`/`gateway_preview`/`gateway_selection` for both builds; the platform part is `PlatformGatewayExchange` (native kernel, or JS bridge `answerGuestCall`/`previewOutput`) | `reads` |

The guest-only calls of the browser are now one TypeScript module (`🏛️ShellHost/🌉️agent-artifact-route/📖️guest-calls/🟦️.ts`), used by the React shell and the wgpu browser bridge.

### Differences left
- The half-built guest-transaction pieces in the program bridge (`GatewayTransaction`, registry, owner) stay unused by this route.
- wgpu has no "held" follow-up state: a replacement is approved or refused at commit, before it runs.

### One history head (`headEditId`)
Definition: the edit id of the newest applied edit (highest `seq` among applied rows with an `editId`), empty when none. It is what `history_get` lists as `editId`, and what `expectedRevision` compares together with `artifactId` and `cursor`. Before, the headless gateway and both shells stamped the verb (`actionId`).
One Rust function (`history_head_edit_id`, kernel history; method `HistoryPatch::head_edit_id`) serves the headless gateway and the wgpu shell; TypeScript twin `historyHeadEditIdV1`. Shared cases: `heads` in `📖️shell-reads/🔣️.json` (gateway test and React route test).

### Thirteenth pass: what was checked
- Bun: agent-artifact-route 41 pass; bridge artifact-routes 24 pass, 2 fail (hook tests written for Vitest, `beforeAll` inside a test); replacement guard end-to-end 5 pass; host-cancel 5 pass; typed-download 6 pass.
- `tsc` over ShellHost and the wgpu plugin bridge: 27 errors, none in files of this pass.
- Rust: not compiled. Central round 23 stopped at `AgentRun: Clone` (fixed), so nothing downstream of `agent-elements` was checked. The wasm build of these crates is not covered by the native rounds at all.
- Not run: the framework plugin-runtime suite (needs a DOM), any live shell, the new mode-switch branches of `applyModeChange`.

### Other gateway frames and shell commands
| Request | TypeScript shell | wgpu shell (native) |
|---|---|---|
| Gateway frames: welcome, shellCommand, appCommand, approvalRequested, approvalResolved, approvalWithdrawn, agentPresence, agentToolCall, agentToolResult, agentReply, pong, bye, refused | all 13 have a case | all 13 have a match arm |
| Shell commands the gateway builds: FocusWindow, SetActiveTool, SetActiveUtility | shell reducer | `agent-shell-state` handles every `ShellCommand` variant |

A departed owner now gets a refusal from the wgpu shell instead of silence; the bridge inline test was updated to expect it (not run).

## Twelfth pass: remaining TypeScript failures
| Failure | Cause | Fix | Result |
|---|---|---|---|
| commit-witness transport, escrow, control | tests sent witness pages on lane 16; the lane is 17 since `eb2e735fa3c9` | tests | 10, 11, 12 pass |
| `operation-completion.test.ts` (plugin) | parser accepted operation id `0` and faults over 4096 characters, both refused by its schema (parser from `d9a463a0f42c`). The `revision` key was never accepted | parser; the worker registry now cuts guest faults at 4096 | 4 pass; registry tests 3 + 3 pass |
| `execution-lease/capability.test.ts` | descriptor schema lacked `pickerCustodyReceipts`, present in the Rust manifest and the worker lease since `eb2e735fa3c9` | schema | 2 pass |

### Still failing
- `📇️registry/🧪️tests/🧬️semantic-source-pairs`: all 75 committed plugin descriptors say `appChannelVersion` 25, the schema says 26. This follows from the version pin 25 → 26 done in this work. The descriptors are build output (JSON plus binary pair) and need the plugin components rebuilt and described.

### Not verified
- Round 22 stopped with `only 5940 MB of disk space left` and reported no compile diagnostics for this code. None of the new wgpu code or its Rust tests has been compiled or run.

### Last TypeScript runs
agent-artifact-route 38 pass; bridge artifact-routes 24 pass, 2 fail (`useAgentBridge` hook tests: `Cannot call beforeAll() inside a test`, a runner mismatch under Bun — they are Vitest tests); descriptor-verification 23 pass.

## wgpu replacement guard (parse-checked only, NOT COMPILED, NOT RUN)

Closes the gap E showed: wgpu checked approval only before dispatch.

- `AgentBridge/🎯️targets/🧊️wgpu/🚧️replacement-guard/🦀️.rs`: cause tracking and the hold decision, twin of React's guard; its test replays `🧵️follow-up.json`.
- One gate: `queue_owned_host_effects` drops the whole batch of an unapproved `LoadDocument`/`LoadOperationDocument` (native and wasm). Every agent verb (commit, viewRun, historyVerb, frameworkHistory, undo, redo) is its own run.
- Commit answers `approval.required` and keeps the plan, so the gateway asks the person; follow-up polls answer `held`; a hold after a final answer sends `lateReplacement` (reply id 0) once; an unapproved hold expires after 10 minutes with a notice. EN and DE.
- The cause follows deferred actions, held batches, extension invocations, file and media picks, typed operations and their publications.

Weaker than React:
- wgpu publications name no operation: any completed publication settles all operations of that instance, and a load without origin in a publication is charged to the instance's last agent operation (it can hold a person's later load, never apply an agent's).
- A picker does not keep the run `running`; a late pick is held and told as a late notice.
- Picker follow-ups are bound by (controller, action) until a person's own pick of the same action.
- viewRun, historyVerb and undo have no transaction id, so a late hold there tells only the person.

Other destructive paths: only the two load effects replace a document through effects. Sync, reseed, folder restore and document opening call the program's load directly; none is reached from effects, and whether an agent verb can reach folder restore or an archive open was not traced. Backbone writes, downloads and clipboard writes are ungated, as in React.

## Guard follow-ups (Rust parse-checked only; TypeScript tested)

Supersedes the "Weaker than React" and "not traced" notes above.

### Agent reach to loads outside effects
Paths are under `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/`; `S` is `🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/`.

| Path | Reached by | Gate |
| --- | --- | --- |
| wgpu open artifact file, `S🔀️actions/🎬️shell-actions/🎯️dispatch-action/🦀️.rs:139,143` | view_run, history_apply, transaction (any controller) | `…/🎯️dispatch-action/🦀️.rs:92` |
| wgpu `importArtifactDocument` | same | `:92` |
| wgpu folder/file/remote attach, reconnect, kept file (`S…/📎️sync-attach-and-open/🦀️.rs:46,62,261,291,299`, restores at `S🪝️window-actions/📎️local-folders/🦀️.rs:39,111`) | only controller `framework.sync`; agent verbs carry the app's controller, so not reachable today | `:92` anyway |
| wgpu space open loading a document directly, `S🔀️actions/📨️command-dispatch/📨️dispatch-app-switch/🦀️.rs:619` | a guest `Navigate` effect or ui_command | `:618` |
| wgpu ui_command `setActiveExample`, `S🚰️frame-pumps/🪞️agent-shell-state/🦀️.rs:459` | ui_command; it was unguarded, a person's action as far as the guard knew | now its own run, `:128` |
| React archive import and natural file open, `🏛️ShellHost/🖱️shell-actions/🧭️input-funnel/🟦️.ts:149,153` | view_run, history_apply, transaction | `:144` |
| React sync attach, `…/🧭️input-funnel/🟦️.ts:211` | `framework.sync` only | `:144` |
| React ui_command `setActiveExample`, `🏛️ShellHost/🪞️agent-shell-state/🪝️port/🟦️.ts:70` | ui_command; it was dispatched without agent provenance | declared agent run |

Not gated, because they change no document: app and role switch (carries the same archive, `…/📨️dispatch-app-switch/🦀️.rs:418`), export and save. Sync reseed and backbone events are not caused by agent verbs. React's space navigation (`🗄️shell-uri-documents`) was not traced past the `Navigate` effect.

### Late holds after runs without a transaction
`state.lateReplacement` carries `{txnId}` or `{verb}`; the gateway notice carries the same member (`🌉️mcp/🧵️bridge/🪢️session/🤝️handle/🦀️.rs`). viewRun, historyVerb, undo/redo and ui_command report in both shells.

### Named operations
Completion publications carry `operation` (`🐚️plugin-bridge/🧾️typed-operations-and-handle/🟦️.ts`); wgpu settles exactly that operation and remembers which operations a person started. Limits: background-turn publications carry effects without a name (charged to an unsettled agent operation, else to the instance's last operation); native folds late completions into the next reply, where a load without origin in a person's reply is not attributed; ui_command refusals answer the command with `approval.required`, and no approval path re-runs a ui_command.

### Tests
Fixture `🧵️follow-up.json` has three new cases (person's later load, direct load, approved direct load). Bun: guard 13/13, artifact route 42/42, agent-shell-state 93/93. AgentBridge hook suites fail under Bun (`beforeAll() inside a test`, Testing Library under Bun); vitest was not run (the repo runner's policy is required). Rust tests not run.

### wasm32 check for central run
```
repo cargo --store=shared --configuration=prototype -- check --keep-going --target wasm32-unknown-unknown -p semio-renderer-wgpu-agent-elements -p semio-renderer-wgpu-program-bridge -p semio-renderer-wgpu-shell-surfaces -p semio-renderer-wgpu-shell-actions -p semio-renderer-wgpu-shell-window-actions -p semio-renderer-wgpu-shell-frame-pumps -p semio-renderer-wgpu-shell-pointer -p semio-renderer-wgpu
```
Native tests for these changes: `repo cargo --store=shared --configuration=prototype -- test -p semio-renderer-wgpu-agent-elements -p semio-os-mcp`.

## Three gaps found by the live harness

### 1. Shell command argument contract
- `ui_state includeCommands` publishes each command's argument schema from the shell schema, and `ui_command` now validates against that same published schema before decoding. Law: `every_listed_argument_contract_is_exactly_what_ui_command_admits`; AJV twin in `🌉️mcp/🧪️tests/🎮️ui-command/🟦️.ts`.
- The reported case was not reproduced: `ui_state` did list `plugin` as required for `plugin.register`. The real disagreement was the opposite one (admission accepted omitted nullable fields that the listing required). Nullable fields must now be passed as `null`.

### 2. Clipboard
- `framework.copy/cut/paste` were already published (deduplicated, not per app) but failed headless on the scope `shell.clipboard` and carried no payload. They now need `artifacts.read` (copy) or `artifacts.write` (cut, paste), return a typed `ClipboardFragment` in `clipboard` (copy, cut) and take it as `fragment` (paste). No system clipboard is read or written.
- Schema `🧰️framework/🔨️modules/🎠️kernel/📋️clipboard/🧬️schema/📋️fragment/🔣️.json`.
- Other filtered action classes (the catalog keeps the Agent audience only): Input audience (selection and interaction kind verbs are reachable through `view_apply`; raw pointer and gesture-route verbs are not published by design) and Chrome audience (view verbs outside the palette, reachable through `view_apply`). Per-app copies of framework commands are deduplicated into `framework.*`.
- Open: the clipboard preview is one synchronous turn with no window config.

### 3. ui_command approval and rerun
- A command the shell refuses with `approval.required` now answers `APPROVAL_REQUIRED` with an `approvalHandle` bound to that command and its arguments; the rerun with the approved handle is dispatched as approved. Destructive commands are dispatched as approved after their gate (before, the shell refused them again).
- `GatewayToShell::ShellCommand` has a new field `approved`, set only by the gateway's approval gate (Rust and TS codecs, `📨️frames.json`). wgpu and React pass it to the replacement guard.
- Fixture `🌉️mcp/🖥️ui/🧪️tests/🧫️fixtures/📄️ui-command-replacement/🔣️.json`, law `a_ui_command_the_shell_refuses_as_a_replacement_reruns_approved_after_a_human_approval`.
- Open: React holds a replacement late (state notice `lateReplacement`), so a non-destructive command there still answers ok and gets no gateway approval handle. This path is wgpu only.

### Verification
No Cargo build (central round). Changed Rust files parse (`rustc -Zparse-crate-root-only`). No schema mirror changed by part 3.
- agent-lane-preview oracle 9 cases, agent-lane carriage oracle 26 cases: pass.
- clipboard-fragment-oracle cases=6: pass.
- ui-command: pass. Bridge frames: 2 pass, 0 fail.
- AgentBridge frame-codec: 41 pass, 1 fail; tool-call-lifecycle: 0 pass, 10 fail. All 11 stop at `vi.stubGlobal`/Testing Library under the repo's Bun runner, so the React hook path (`🔸️part2` passing `frame.approved`) is not verified.
