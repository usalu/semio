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
