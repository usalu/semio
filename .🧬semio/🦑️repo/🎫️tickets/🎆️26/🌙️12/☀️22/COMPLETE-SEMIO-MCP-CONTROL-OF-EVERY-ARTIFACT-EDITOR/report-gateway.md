# 📜️ Gateway: audit rows re-checked on 2026-12-23

`MCP/` = `🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp`. "Probed" = called over stdio with the official MCP TypeScript SDK client (`mcp-client.mjs`), with throwaway folders below `🗑️generated/mcp`. Probe scripts: `probe-list.mjs`, `probe-exercise.mjs`, `probe-second.mjs`, `probe-history.mjs`.

## Probes of the binaries

- Binary of 2026-12-22 23:09: 37 tools, 7 resources, 7 resource templates, 5 prompts, `resources.subscribe` advertised.
- Without any plugin model these work: `context_resolve` (en, de), `capabilities_search`/`describe`, `ui_state` (65 commands), `ui_command` (locale `de`, theme `dark` read back), `ui_focus`, `ui_reveal`, `ui_dialog_open` (all `shell: headless`), `conversation_reply`, `inference_list`, the five prompts, and on the built-in kind `os.agent.probe/v1`: `artifact_create`/`open`/`snapshot`/`state`, `history_get`, `history_apply` (commitCheckpoint, createAlternative, undo, redo, switchAlternative, checkoutCheckpoint).
- Typed refusals for unknown ids: `action_*`, `transaction_*`, `history_undo`/`redo`, `job_*`, `inference_events`/`cancel` answer `NOT_FOUND`.
- Faults found: `history_apply` with an unknown alternative or checkpoint answered `INTERNAL`; no `resources/updated` after any `history_apply` or UI command; `view_get` on an opened probe said "call artifact_open first".
- Binary rebuilt on 2026-12-23 03:54 with the fixes (probed): `history_apply` that changes something notifies `semio://artifact/probe` and `/history`; an unchanged or refused one notifies nothing; `ui_focus` notifies `semio://window` and `semio://ui/active-context`; unknown alternative/checkpoint answer `NOT_FOUND`; facet `notices` answers `[]`; `view_get` names the probe.

## Audit gaps, current state

| Gap | State | Evidence |
|---|---|---|
| 1 deployed gateway lacks 8 tools | Binary has all 37. The `semio` server connected to agent sessions was not rebuilt or reconnected here. | probe-list |
| 2 nothing compiled or run | Gateway binary builds. Test results below. | this report |
| 3 plugin models | Open, not part of this task. No editor was run against a real guest here. | |
| 4 missing tests (`view_*`, `transaction_*`, `action_cancel`, `checkoutCheckpoint`, `switchAlternative`, `setHistoryCommandFilter`) | Tests were already present (`🎥️headless-view-session`, `🎬️action-lifecycle.json`, `history-branches.json`, `history-verbs.json`). Added the refusal cases for unknown checkpoint/alternative. | code, test results below |
| 5 `history_undo` needs a token | By contract: `history_apply` covers any edit. | contract.md |
| 6 document replacement drops checkpoints | Open (store has no whole-snapshot event). Replacement stays behind human approval. | report-B.md |
| 7 no settings route | Already closed: `ui.locale.set`, `ui.theme.set`, `ui.appearance.set`, `ui.layout.set`, `ui.terminology.set`, `ui.revealDelay.set`, `ui.keybinding.set/reset`, merge policy. Headless values live in the gateway process and are lost on restart. | probe-exercise |
| 8 `ui_focus`/`ui_reveal`/`ui_dialog_open` need a shell | Already closed: they run on the gateway-held state. Tool descriptions still said "attached shell"; corrected (EN, DE). Headless accepts any window or dialog id, because that state knows no open windows or app dialogs. | probe-second |
| 9 drafts and notices not facets | `draft` was already a facet. Added facet `notices`: what editors told their human on committed runs, newest 32 per artifact, held by the gateway process. Notices of saga (`transaction_commit`) members are not recorded. | probe-history, `notice-log.json` |
| 10 keyboard-only editor actions | No separate route needed: nudge and PageUp/PageDown selection cycling are key handlers over mutations and selection an agent reaches through `view_apply` (which lists every audience); Enter-on-grip, Ctrl+K, `/`, `?` were removed from the shortcut maps (report-G). Search is `ui.search.setOpen`/`ui.find.setOpen`. Read from code, not run against a guest. | `MCP/🎥️view/🦀️.rs` |
| Events and subscriptions (row 33) | Fixed. Before: only `action_invoke`, `artifact_create`, `artifact_open` notified; `transaction_commit` and `history_undo`/`redo` had table rows that never matched their output. Now: the two reports carry `artifactIds`; rows for `view_apply`, `history_apply` (only when `changed`), `conflict_resolve`, `ui_command`, `ui_focus`, `ui_reveal`, `ui_dialog_open`; per-window, per-selection and per-inference-field subscriptions match; a shell state published by an attached shell and hub-delivered edits notify too. | `🔔️resource-effects.json`, probe-history |

## Still open or not verified

- Not run against a guest or a shell: `notices` from a real editor, hub-delivered edit notifications, attached-shell state notifications, `transaction_commit`/`history_undo` notifications end to end (the probe kind declares no action; covered by the effect corpus only).
- No notification for edits another process writes into a folder workspace, nor for `semio://job/{handle}` when a job ends.
- `semio://ui/agent-messages` is listed but answers an error without a shell.
- The `notices` and effect corpora have no third-party oracle; the MCP SDK client is the oracle for delivery end to end.
- TypeScript suites and `repo` schema-mirror-check were not run; the mirror was written with `schema-mirror.mjs` from the rebuilt binary and differs from before only by the `notices` facet.

## Files changed (live tree and build copy)

Under `MCP/`:

- `📣️notify/{🦀️.rs,🧪️tests/🔬️quick/🦀️.rs,🧪️tests/🔔️resource-effects.json}`
- `🧵️bridge/🪢️session/{🦀️.rs,🤝️handle/🦀️.rs}`
- `🏠️workspace/🛂️gateway-backend/🌐️hub-session-documents/🦀️.rs`
- `🔀️dispatch/{🦀️.rs,🔌️channel-port/🦀️.rs,🧪️tests/🔬️quick/🦀️.rs,🧪️tests/🧫️fixtures/notice-log.json}`
- `🏠️workspace/{🕰️artifact-history/🦀️.rs,🧪️tests/🔬️quick/🕰️artifact-history/🦀️.rs,🧪️tests/🧫️fixtures/history-branches.json}` (the Rust test differs between the trees by another worker's line; the edit was applied to each)
- `🎥️view/🦀️.rs`, `🖥️ui/🦀️.rs`
- `🧬️schema/{🕰️history-tool-schemas/🦀️.rs,🔣️.json,🟦️.ts}`

## HTTP transport repair (after the first combined test run)

The first run ended without running a test: `semio-os-mcp-http-transport`'s quick test expects `HttpTransportState::new -> Result` and `HttpConnection.pending`. The source with that HTTP worker thread had been overwritten by a stale bulk publish (1797756548079). Merged it back (3-way) into `MCP/🚚️transport/{🔁️http-transport-state,📬️http-dispatch,🧾️http-surface}/🦀️.rs` with the security edits kept, and added `requests` to the long test's `HttpState`. Not compiled yet.

## Test results

The coordinator merged `gateway-tests.sh` into `security-tests.sh` (syncs the copy, tests every `semio-os-mcp*` crate and `semio-os-shell`, then http-transport on its own). Log: `🗑️generated/shared/security-tests.log`. My triage share: `📣️notify`, `🧵️bridge` session, `🎥️view`, notices, http-transport. No result yet: the tests are unverified.

## Lost source restored for the plugin-runtime tests (2026-12-23 08:08)

The test build of `semio-os-mcp-plugin-runtime` failed on three names that history shows were in the source and were overwritten by older copies; restored in both trees: `retain_open_continuation` (instance opening keeps an unadmitted lifecycle receipt), `ArchiveLoadBudget` (150 s budget that progress extends up to the 300 s policy in `archive-load-budget.json`) and `archive_has_owned_members`. A name check over all `semio-os-mcp*` test code found no other undefined project names (names only, not signatures). Not compiled yet.

## Test results of 2026-12-23

First complete run (`security-tests.txt`): 486 passed, 18 failed, 2 packages did not compile (both one-line test errors, fixed; `gateway-rest.txt`: build clean, capabilities 44/3, workspace 13 then a crash). Crashes were the runner's missing `RUST_MIN_STACK` (added to `test-each.py`). `semio-os-mcp-http-transport` 68/0 and `semio-os-mcp-dispatch` 63/0, including the notice log test. The `notify`, `history` and headless UI tests live in `semio-os-mcp`, which crashed before finishing: their result comes from the reruns, not claimed here.

My share of the failures:

| Failure | Cause | State |
|---|---|---|
| bridge fixture count 18 vs 19 | a `GatewayToShell` fixture was added without the count | fixed, queued |
| extension router table | fixture and `headless-evaluation.json` lost `mountedWindowAppIds`/`contextCases` to a stale publish | restored, queued |
| archive load budget 150 s vs 210 s | the constant of the restored budget was also lost | restored, queued |
| process arena | child crashed without `RUST_MIN_STACK` | passes when run with it |
| catalog missing-model refusal | EN/DE change | fixed by the security agent |
| shell panel size 320 / 320.0 | covered by the runtime batch 2 canonical number form | not changed here |
| `probe_document` cursor, `original_pack_receiving`, `guest-input-slot`, hub-remote `elapsed_projection_fence` | retained-clone grant admission in the framework value and job retention code | open, not diagnosed |
| capabilities `search_long` (3) | plugin declarations (bim descriptions, export verbs not marked destructive, undeclared drop gestures) | open, plugin owners |

Queued: `gateway-share.sh` (bridge, plugin-runtime, process-arena), results in `gateway-share.txt`.

## Rerun of my share (`gateway-share.txt`, 2026-12-23 09:46): 312 passed, 7 failed, everything compiles

Green now: bridge 23/0, tools-gateway 98/0 (incl. the attached dialog case), process-arena 1/0, the extension-router table, the archive load budget, the action lifecycle fixture and the headless `ui_focus` marker. `semio-os-mcp` 161/3.

| Still failing | State |
|---|---|
| `authenticated_hub_discovery` 25 vs 26 | the build copy's `📇️directory/…/document-execution-target-lease-v1` fixture is stale; live has 26. Copy it before the next run |
| `past_reads_report_progress_and_stop_when_cancelled` | product defect: folding a longer history log fails with `same insufficient grant repeated [retirement-physical-demand]`, so `history_get`/`artifact_state` can fail on long histories. In the framework's history retention, not diagnosed |
| `canonical_pair_validation…` (history ledger dropped before its owners retired), `guest-input-slot` | same retention family, not diagnosed |
| `binding_cancellation_law`, `export_cancellation` | need built `wfc` / `note` plugin models |
| `compile_cancellation_law` ("requesters never joined one running compile") | not diagnosed |

## The two cancellation laws (2026-12-23 09:50)

- `compile_cancellation_law`: test obsolete, not a sharing defect. The gateway's runtime is the owned interpreter; `isolated_compile_target` answers `None` for it, so no compile worker is ever started and `live_component_compile_workers()` stays 0. Concurrent requesters of one component are shared in process by `ComponentPreparationGate` and the component cache (read in code, not measured). `CompileFlight` and `compile-component` are unused by this runtime. Open decision: remove them and rewrite the law for the in-process preparation.
- `export_cancellation`: not slowness and no renamed phase. The log shows cases `opening-guest` and `archive-admitted` passed, then the export finished successfully (60 s test) without ever reporting `reading-document` above 0: that report was only sent on a `MediaOut` turn that answered `MoreWork`. Now every turn of an admitted `MediaOut` reports it (`🔁️exchange-turns`, live and copy). Not compiled, not rerun (the built binary had been pruned).
- The stale `📇️directory` lease fixture is in `sync-list.txt`.

## Preparation flight replaces the gate (2026-12-23, after the coordinator's decision)

- Product defect behind the law: the in-process preparation ran on the first requester's thread, so its cancel threw the work away and the waiting requesters started over. Now one `PreparationFlight` per content hash runs on its own thread; a cancelled requester leaves at once, the others keep the same preparation, and the last one leaving stops it and publishes nothing. `component_preparations_started` / `live_component_preparations` count it. `🏠️workspace/🧊️compiled-components`, live and copy.
- `compile_cancellation_law` and its fixture rewritten around this (4 rows unchanged). Parse-checked only; not compiled, not run.
- Old compile-worker code (`CompileFlight`, `compile-component`, `set_component_compile_worker`): kept. No production caller builds a Wasmtime runtime for this module (every caller passes `shared_plugin_runtime()`, the owned interpreter; only MCP crates depend on it, not `semio-shard` or the hub), no cargo feature or configuration selects one. It is still reachable through the public `scoped_compiled_component` (takes any `GuestRuntimes`) and the `compile-component` subcommand; `export_cancellation`, `binding_cancellation_law`, a testkit worker test and `crate-boundary.test.ts` name it, and the live tree of this module differs from the copy (other machines edit it).
- Both cancellation laws are test targets of `semio-os-mcp`, which the reliability agent's queued run already builds and runs.

## `view_apply` on the live note run (2026-12-23 11:55)

Reproduced on `gateway-live` (built 10:41) with `probe-view.mjs`: `view_apply` of the published `framework.interactionSelect` answers `NOT_FOUND unknown capability`.

- Selection: the current source admits framework verbs on a selected view session (the routing file was changed about 11:35, after that binary was built; not by this agent). Extracted as `admit_target_run`; new law walks every verb `view_get` publishes for the note and CAD sources through it.
- Camera: a guest's `interactive-job.agent-lane-view-only` (and `app.command.no-effect`) refusal arriving as an error instead of an error frame escaped as `INTERNAL`. Both paths now preview it as a view-session run (`artifact_app_frames`, corpus `view-only-refusals.json`).
- Neither is compiled or run. Both reach the build copy through `sync-list.txt` when the queued `history-gateway.sh` turn starts; rerun `probe-view.mjs` or `all-editors.mjs --failed note` against that binary.

## Cancelled preparation ran on (2026-12-23 12:05)

- Cause, read in code: the law's signal is right (it cancels once every requester hears `CompilingComponent`), but the step behind that signal, `OwnedRuntime::compile_component` (parsing the whole 129 MB component), had no cancellation point; only actor preparation had one. The requesters were answered in time, the thread ran on until the parse ended.
- Fix: `parse_observed` through `CoreModule`, `ComponentArtifact`, `OwnedSemioArtifact` (asked before every section and function body), `compile_component_observed`, `GuestRuntimes::compile_observed`, used by the preparation flight. Parse-checked only; not compiled, law not rerun. Live tree; `sync-list.txt` takes it into the copy with the next held turn (`sync-mcp.py` leaves out the one function the copy defines elsewhere).
- `export_cancellation` passed in `reliability-tests.txt` (1/0).

## Four `workspace_long` failures, "cleanup reserve leaves no requested semantic authority" (2026-12-23)

- Cause (by arithmetic over the refusing condition in `🖥️host/🔔️wake/📃️policy/📥️operation`): an operation is issued only if `root.operationFuel` exceeds the work fuel of the cleanup, transit and infrastructure reserves. The long tests paired the shipped operation policy (infrastructure 2e9) with the test driver policy (`operationFuel` 1e9). Not the retained axes and not a per-turn limit.
- Shipped configuration: not affected (40e9 > 2.011e9). A hand-edited policy pair would still be refused only at the first call, not at startup.
- Change: the long tests use the shipped driver policy, as the gateway does; the test driver fixture's `operationFuel` is the shipped 40e9; the policy law now checks work fuel, execution fuel and lifetime for both.
- Not verified: the policies are compiled into the binaries (`include_str!`), so `--built` cannot show it; needs the next test build (`sync-list.txt` carries the files).

## Policy pairs that cannot work are refused at start (2026-12-23)

- `GuestRelayOperationCaps::reserve_shortfall` (host, `📥️operation`) is the one arithmetic: items, copy, capacity and release bytes (sum of the three reserves must stay below the operation's), depth, operation fuel, execution fuel, lifetime, and the guest/host cleanup time. `bind_request` refuses by it; the gateway's `require_fitting_policies` calls it for `stdio` and `http` at start and names both files, the field and both numbers in EN and DE.
- One behaviour change: a reserve that takes exactly all of a retained currency is now refused too.
- Corpus `🎚️config/🧪️tests/🤝️policy-pairs/🔣️.json` (shipped pair plus 8 patched pairs), law in `🔬️bin-quick`. No third-party oracle for this arithmetic.
- Parse-checked only; not compiled, not run. Live tree; `sync-list.txt` takes it into the copy with the next held turn.

## Selection after view_apply (coordinator follow-up, 13:0x)

**Cause:** not session state. Note's `blocks` domain holds tree row ids (`note-play-block:<blockId>`). `probe-select.mjs` sent the raw block id: the guest dropped it when it persisted the selection, but its `interactionSelect` reply still listed it (leftover overlay), so `view_apply` answered SUCCEEDED and `view_get` read `[]`. With the row id, live on `.cache/native-mcp/gateway-rel1` (`probe-select4.mjs`): the selection is read back by `view_get`, and is still there after `action_prepare` + a refused `action_invoke` of `deleteSelection`. Not checked: across a *committed* action.

**Fix (not compiled, not run):** `view_apply` reads the selection back after `framework.interactionSelect` (replace/additive/range) and answers `NOT_FOUND` with `details {domainId, dropped, selected}` when a target was not kept (`🎥️view/🦀️.rs` `require_kept_pick`, law over `🎥️view/🧪️tests/🧫️fixtures/picks.json`). Costs one extra selection read per pick.

**Open, seen live, not fixed (guest/runtime side):** a view verb the guest refuses (e.g. an unknown `merge` label) took 48-70 s to answer on a loaded machine (load average 11-15), and the guest instance was reloaded before the next command, which loses selection and other instance state.

## Gate review: view_apply, ui_command, job host

No other path to a declared verb without the gate was found by reading the code (no test run by me).
- Headless `view_apply`: tool scopes, then `needs_view_gate` (scopes + approval) for view/shell/interaction and framework verbs; every other declared verb goes through `ActionAdapter::invoke`.
- Attached `view_apply`: declared verbs go through `ActionAdapter::invoke`; framework verbs through `require_view_verb`; delegated principals cannot run verbs live.
- `action_invoke` of a view-only verb: approval gate before the view session run.
- `ui_command`: static shell capability list, none runs an app verb; admission checks scopes; destructive ones need approval.
- Job host: runs only jobs the guest spawns itself.
- Limits: framework verbs without a catalog entry have no declaration, so they get only the `view_apply` scopes and the action-kind check. Follow-ups a guest raises itself (`DispatchAction`, `InvokeExtension`) run under the parent verb's admission. Only verbs marked destructive need approval; export commands are not marked so.
- gateway-live at 13:00 is a build that cannot edit with the 11:16 note model (see report-reliability.md); the selection probes above used gateway-rel1.

## Discovering pick targets (coordinator follow-up)

**What the guest publishes today:** target ids live in (a) the guest's interaction topology (`interaction_topology`, id + granularity + parent), which no app command reads; (b) rendered surfaces (tree rows, pick maps), which the headless gateway does not drive (`SurfaceVisible`, patches, acks); (c) the selection itself, readable via `LocalInteractionQuery`.

**Available now, generic, no guest change:** `framework.selectAll`, then `view_get` `selection`, lists a domain's ids (live on `gateway-rel1`, note: `probe-select-all.mjs`). It replaces the selection, gives no labels or document ids, and was not tried on other editors. The `NOT_FOUND` remedy and the `view_apply` description now say this (not compiled).

**Asked for and not done: a `view_get` target listing. It needs guest code.** Proposal: one framework-level (not per-plugin) paged read that returns the topology of every declared domain, e.g. as a second kind of `LocalInteractionQuery`. The gateway then derives `documentId` and `label` from the document (target id equals, or ends with `:` + a document node id), lists them under `untrusted`, and `view_apply` accepts a document id where exactly one target maps to it. Coverage: `Topology` domains fully, `Flat` domains as far as the app lists entries, `UiTree` domains only once surfaces are rendered, `PathDelimited` none. It changes the app channel, so it belongs in the plugin wave with a version bump. The alternative without guest code is a headless surface driver in the gateway; larger, and it would only see rendered rows.

**`all-editors.mjs` selection check:** now picks a target listed via `selectAll` (syntax-checked only; editors agent told).

## Target listing (approved, written, waiting for its build turn)

`targets/apply.py` holds the change; `targets-check.sh` (queued, after the set 1 turn) applies it to the copy, checks guest and gateway, applies it to the live tree only when green, and runs the view tests. Nothing of it is compiled yet. No new command or frame: a new `ReadState` part `targets`, so it rides on the channel 27 step (set 2; needs rebuilt plugin models).

- Guest: one method on the framework render context, one `read_state` arm; no per-plugin code.
- Gateway: `view_get` facet `targets` (paged with `targetCursor`/`limit`, inside `untrusted`), `documentId` and `label` derived from the document; `view_apply` accepts a document id that stands for exactly one target (reported as `invocation.mappedTargets`). Attached sessions answer the facet as unavailable.
- Fixture per hierarchy: `🎥️view/🧪️tests/🧫️fixtures/targets.json`. No guest-side test.
- Schema mirrors (`schema-mirror.mjs`) must be regenerated after a gateway build.

**Coverage over the 100 editors** (`count-domains.py`, static declarations, not run):

| hierarchy | domains | editors | listed headless |
|---|---|---|---|
| topology | 63 | 47 | yes |
| flat | 23 | 20 | as far as the app lists entries |
| uiTree | 90 | 37 (all stdio) | no: exists only in a rendered tree |
| pathDelimited | 0 | 0 | no |

By editor: 40 topology only, 15 flat only, 4 flat+topology (59 with no uiTree domain), 34 uiTree only, 3 uiTree with others, 4 with no domain. For uiTree the earlier idea "selectAll as the way out" mostly does not hold: selectAll reads the same empty rendered tree unless the editor defines its own select-all. `view_get` says so. A raw pick in such a domain is kept as given (nothing to prune it against). Closing that needs the guest to build the tree topology without a mounted surface, or a headless surface driver.

## UiTree gap: investigation (coordinator follow-up; read from code, nothing run, nothing built)

1. All 90 UiTree domains are one domain, `artifact-tree` (37 stdio editors), declared by `artifact_tree_with` and drawn by one kit, `render_artifact_tree` over `ArtifactTreeAdapter` (call sites: 76 `_snapshot`, 7 `_provider`, 7 direct). No editor builds its own body. Ids are index paths, `artifact-tree.n.<i>.<j>`.
2. Building the tree and reading it is not enough: a render materialises only open and windowed rows (`TreeWindows::sliced`). Enumerating the adapter is complete, needs no UI rows, gives labels, and costs one `child_count`/`row` per node (not measured; needs a node cap and a memo per document generation).
3. Without a surface: `interactionSelect` keeps any id, unchecked; `selectAll` selects nothing; `range` cannot span; and after a document change revalidation meets an empty topology with a non-empty selection and prunes it (`build_full_interaction_topology`). So the listing alone would not be enough; the same enumeration must feed `resolve_domain_topology`. No stdio app action reads the `artifact-tree` selection (grep of the stdio plugin).

**Proposed shared change (guest only, no channel change, no per-editor code):** the framework installs a target collector and calls the app's own `render` for `s.stdio.artifact-tree` from the current document; the kit, seeing the collector, walks its adapter into it (id, parent, label) and builds no rows. `resolve_domain_topology` (UiTree, nothing rendered) and the `targets` part use the result. Touches the framework render context, the tree kit and the `targets` code; all stdio component models are rebuilt.

## UiTree targets without a surface (approved; written in the live tree, not compiled, not in the copy)

- `🔌️plugin/🕹️interaction/🎯️tree-targets/`: the bounded walk (page, named lookup, range span; cap 4096 rows, `more` when it stops) and the pending-query slot the framework sets around the app's own `render`. Fixture `tree-targets.json`.
- Render interaction module: a `uiTree` domain resolves through that walk before the rendered cache (picks, range, `selectAll`, revalidation after a document change). A pick of only unknown rows leaves the selection unchanged; unknown rows among known ones are dropped. The gateway already answers `NOT_FOUND` for a dropped id. Hover keeps using the mounted tree.
- Stdio kit: `render_artifact_tree` answers the query from its adapter. A law compares the walked ids with a fully opened mounted tree over the kit's own fixture; another reads a synthetic million-row artifact and prints times.
- Limits: the ids are index paths, so after a document change a selection survives by position: inserting or removing a sibling before a row moves the selection to another row. `selectAll` stops at 4096 rows. No real PDF or DWG tree has been measured (no stdio component model is built, and nothing is compiled).
- Still to do after `targets-check.sh` is green: copy these edits into the build copy by anchors, and page the `targets` part itself (`from`/`count`, `label`, `more`), which today returns at most 4096 rows of a tree without labels.

**What an agent can do with the `artifact-tree` selection:** read it (`view_get` `selection`), set it so the person sees the row highlighted in an attached shell, and use a row's position to find the value: the indices follow the snapshot details tree. No stdio action reads it. Proposal, not built: the snapshot edit verbs accept a target from the selection, the kit resolving the index path to the snapshot path through the same adapter (`resolve`), so "change what is selected" works without the agent composing paths.

## Truncation, positional ids, stale picks (coordinator follow-up; in the live tree, not compiled)

- `selectAll` on a tree domain that stops at 4096 rows answers `invocation.output.truncated = [{domainId, selected, more: true, total: null, en, de}]`. The total is not known without walking the whole document.
- `view_get` marks tree domains in `untrusted.content.positional`: the domain ids, the revision stamp to pass as `expectedRevision`, and the rule in EN and DE. Read from the app's manifest, no guest read.
- `view_apply` needs no change for stale picks: its optional `expectedRevision` is already checked before any verb, headless and attached, and answers `REVISION_CONFLICT`.

## Proposal, not built: stable row identities

Add `fn identity(&self, path) -> Option<String>` and `fn locate(&self, identity) -> Option<path>` to `ArtifactTreeAdapter`, default `None`. A row with an identity gets the id `artifact-tree.i.<identity>`, others keep the positional one, and `positional` lists only domains that still have positional rows. `locate` must be an index lookup, not a walk, to keep picks bounded.

Natural ids seen in the models (field search only, not checked per adapter): PDF object references (`ObjRef`); DWG handles (`handle: u64`); IFC `global_id` for rooted entities and the STEP instance number for the rest; STEP instance numbers; DOCX/XLSX/PPTX and SVG/glTF carry string ids or names on some nodes only (shape id, sheet id, element `id`); XML-like trees already label rows by `name`/`r`/`id` attributes, which are not guaranteed unique. PDF, DWG, IFC and STEP are the cheap, safe first step; plain lists, CSV, text and pixel arrays have no identity and stay positional.

## One action-address rule (coordinator follow-up; live, parse-checked, not compiled)

- Cause: the view session runs verbs through `handle_action_invocation`, which asked `window_action("*", id)`; only `preview_addressed_action` and the revision fill treated `*` as app scope. 53 of the 100 editor kinds declare app-level view or shell verbs that hit this (450 kind/verb pairs; `setCamera` 17, `copyEntities`, `setSelectedCheckId`, `clearPreview`, `viewportAct`, `previewRemedy` 15 each; `count-view-actions.py`, static).
- Now: `addressed_action` / `action_scopes` / `address_fault` on the action registry; all three guest paths call them. Unknown address: `action.address-unknown`, which the gateway maps to `NOT_FOUND`.
- Paths looked at that resolve no action address: `ui_command` (shell capabilities only), spawned jobs (the guest's own). The reactor's view admission already accepts `*` as "the active window kind" and only projects the view; left as it is.
- Law: `🪟️window-kits/🧪️tests/🧭️action-address` (rule and refusal over a fixture trimmed from the note descriptor). It tests the rule, not each of the three callers. The catalogue check is `count-view-actions.py`, a static one: every declared app-level action is in the app registry, so it resolves; no app lacks a window kind.

## Content stamp follows content alone (coordinator follow-up; live, parse-checked, not compiled; gateway code only)

The stored pair is the genesis pack plus the history, so a stamp over it moved on every undo and redo. It is now `composition_content_stamp(head snapshot, member packs)`, the form inference already used, read through `HeadlessWorkspace::content_stamp`.

| user | needs | now |
|---|---|---|
| `artifact_open`, `artifact_create`, `semio://artifact` body | content | content stamp; `null` when no installed program can read the document |
| `artifact_snapshot` `contentStamp` argument (read precondition) | content | unchanged check over the new stamp |
| `artifact_state`, `history_get`, `history_apply` outputs | content | content stamp; with `at`, of the past document alone (probe past: `null`) |
| inference source, retained and running results | content | unchanged (already content only); equal content after undo reuses a result |
| `action_prepare`/`invoke`, `view_apply` `expectedRevision`, history verbs | position | unchanged `RevisionStamp` (`headEditId`, `cursor`); never read the stamp |
| `untrusted` provenance `contentSha256` | enveloped bytes | unchanged, a different digest with `headEditId` beside it |
| subscriptions | neither | no use |
| harness `all-editors.mjs` | content | compares the document JSON; comment updated |

No write was guarded by the content stamp, so no conflict check changed. Cost: `artifact_open` now loads the guest to stamp a plugin document. Law with fixture `content-stamp.json` (probe document: undo and redo, two ways to one content, positions differ); the stale-base conflict keeps its existing tests. Schema mirrors must be regenerated after the next gateway build.

## Guest → host bytes (coordinator task; reading only so far, nothing changed)

- Yes, replies are number arrays. The poll reply is JSON (`{"Ok": TurnResult}`); the guest's inline encoder `bytes()` (`⚛️reactor/…/📤️turn-output/🌀️turn-result.rs`) writes every byte as a decimal array element, and the host receives `TurnResult` natively (`OriginalJsonOutputSource`), one retained construction per element. That is the likely 0.15 s per KB (not measured by me).
- Fields, `🎠️kernel/🦀️.rs`: effect payloads (`SendMessage` — every app frame reply —, `PublishEvent`, `LoadDocument`/`LoadOperationDocument` pack and spr, `BlobWrite`, `StorageWrite`, `HttpRequest.body`, `DocumentWrite.ops`, `DocumentOriginalOpen.expected_hash`, `DocumentOriginalUploadPage.bytes`, `CacheDerive.input`, `SpawnJob.input`), `Respond`'s `RequestOutcome`, `TurnStatus::Faulted`, the `fault` of both ingress statuses, and the `Err` fault bytes of every other export's `Result`.
- Fix: `#[value(with="semio_framework_value::bytes")]` (the native receiver then takes one base64 string; an array is refused) plus serde base64, and the inline encoder. The browser shell lifts typed WIT values and does not read this JSON.
- Waiting for the performance agent's answer: it edits the other direction and shares `RequestOutcome` in the same file.

## `SendMessage.payload` as base64 (done in the live tree 16:22, parse-checked, not compiled, not in the copy)

- Guest: inline encoder writes one base64 string; the generic encoder's JSON mirror borrows the field as `JsonWriteNode::Octets`. Host: the native receiver takes `NativeOctets` (`value(with="semio_framework_value::bytes")`); serde uses the same text form and refuses an array.
- Size: the host takes the string in bulk through the paged string receiver, validates and decodes it in place (one buffer), under the existing `JsonReadLimits` of the poll (`max_patch_bytes`, operation capacity).
- Laws: round trip and array refusal (`turn-result.rs`), inline = generic = serde over the updated fixture. Steps independent of length: covered only by the performance agent's 1 MiB `NativeOctets` receiving law, not by a `TurnResult`-level one.
- Not done: the other byte fields. Each also needs the JSON mirror, a serde form (an optional one for `HttpRequest.body`) and fixtures, `PublishEvent` the inline encoder too, so none is attribute-only.
- To check in the build: the wgpu bridge reads effects through the value path, which still accepts arrays, so its TypeScript side is unchanged; the TypeScript types of the `Effect` JSON still say `number[]`.

## Byte-field readers and writers (16:25; live tree; the build copy has the old form at every changed place)

"text" = one base64 string, "array" = decimal array, "typed" = WIT `list<u8>` or a Rust value (no JSON form). `M/` = `🧰️framework/🛍️products/💻️os/🔨️modules/`, `K/` = `🧰️framework/🔨️modules/🎠️kernel/`. Copy column: the form `.cache/native-mcp/src` holds now.

### `Effect::SendMessage.payload`

| place | role | copy | live |
|---|---|---|---|
| `M/🔌️plugin/⚛️reactor/🎟️context/🌉️call/📤️turn-output/🌀️turn-result.rs` inline encoder | writes guest reply | array | text |
| `K/📤️return/🔤️json/🎠️kernel/🦀️.rs` mirror | writes guest reply (generic encoder) | array | text |
| host poll, `TurnResult` native receive (`K/🦀️.rs` `value(with="…bytes::text")`) | reads guest reply | array | text, array refused |
| `M/🔌️plugin/🧠️interpreter/🏃️runtime/🔄️owned-runtime` `decode_owned_result` (serde) | reads guest reply | array | text, array refused |
| `M/🔌️plugin/🖥️host/🧵️shard/📨️shard-frame-and-budget-bridge` serde encode, `📺️renderer/…/🧮️kernel-core` and `M/🏃️run/🧠️wasmtime-node-host` serde decode | Rust to Rust | array | text |
| `M/🔌️plugin/⚛️reactor/🔄️turn/📬️task-resumes-and-wire-effects` serde from a value | reads an app's emitted effect | array | text (its writer, `ToValue`, writes octets, which project to text) |
| `🧰️framework/🔨️modules/🔄️machine` `serde_json::to_string` | log line only | array | text |
| `M/📺️renderer/…/🐚️plugin-bridge/🎛️contributions-and-effects/🟦️.ts` `wgpuBackboneMessageEffect` | wgpu bridge writer (the only TS writer of this JSON) | array | text |
| `M/📺️renderer/…/🌉️ProgramBridge/…/📡️js-calls-and-operation-publications` (`requestedEffects`, value path) | wgpu bridge reader | array | text, array refused with a typed `ValueError` |
| `K/⚡️effect/🟦️.ts` `Effect` type (hand-written, not generated) | type of that JSON | `number[]` | `string` |
| `M/🔌️plugin/⚛️reactor/🧬️wit-bridge`, `🖥️host/🔗️wit-bindings`, `🖥️host/📥️imports`, `📮️publication`, `folder-load`, `async-effect-executor`, `🌐host`, return `💌️message` cursor, MCP `documents-and-backbone`/`projection`, wgpu Rust shell and kernel pool | build or match the value | typed | typed |
| browser shell and workers: `🎭️actor/🖼️wire-turn`, `PluginRuntime/*`, `store/👷️worker/…/turn-effects`, `backbone-worker` | read `effect.val.payload` lifted by jco | typed | typed, never this JSON |
| `M/🔌️plugin/⚡️effect-backbone/🟦️.ts` `EffectSendMessage` | in-memory TS model, imported by tests only | `number[]` | unchanged, not fed by the JSON |

### `Event::Message.payload` (inbound, performance agent's half)

| place | role | copy | live |
|---|---|---|---|
| `M/🔌️plugin/🖥️host/🔁️poll/📥️events` | writes guest input (poll path) | array | text |
| `M/🔌️plugin/🖥️host/🧬️component-codec/🎟️retained-turn` `event_to_wire` (`"payload":message.payload`, also `wire_completion`) | writes `ActorInputWire` (another transport) | array | array, as its decoder expects (it refuses text) |
| guest native receive of `Event` in `ActorInput::Poll` (`K/🦀️.rs`) | reads | array | text, array refused |
| `M/🔌️plugin/⚛️reactor/🧬️wit-bridge`, `🖥️host/🔗️wit-bindings`, event dispatch and control arms, MCP `documents-and-backbone`, wgpu program exchange and kernel | build or match the value | typed | typed |
| `M/🔌️plugin/⚡️effect-backbone/🟦️.ts` `EventMessage` | in-memory TS model | `number[]` | unchanged |

**Two inbound transports** (performance agent, by reading): `event_to_wire` feeds `ActorInputWire`, decoded by the guest's admitted-input and wit-bridge event lift, which takes bytes or an array; the byte-string form applies only to `ActorInput::Poll`, written by `EventJsonSource`. They do not meet. The serde-based Rust paths were followed by reading, not built.

## History-edit and tool-run verbs, and framework actions in search (audit follow-up, 17:39; reading only, parse-checked, not compiled or run)

**Route.** The 13 `framework.historyEdit*` and 7 `framework.toolRun*` verbs are published (framework capabilities) and routed to the artifact's guest with `artifactRef`. By reading, `action_prepare` could not work for them: it previews through the guest's transaction lane, which knows clipboard verbs and app commands only; these verbs are driven on the command lane. Fixed in the gateway: their preview is the view session's (`runs_only_in_view_session`), so `action_invoke` runs them statefully there, with the approval gate as before. Needs a view session: call `view_get` (or pass `context`) first. **No guest change is needed for this.** Not proven: that `historyEditFinalize`/`Commit` never hand back a whole-document load, which the view session refuses.

**Session life and what an agent sees.** The history-edit session and tool runs are guest instance state, not persisted: a reload of the instance (a refused verb, a budget stop, a gateway restart) loses them. An agent sees only each verb's own output: `HistoryPatch` carries no session, so neither `history_get` nor `view_get` shows the open draft, its problems or a tool run's status. Showing it needs a guest read (a `ReadState` part beside `targets`); that is the one optional guest addition.

**Tool runs and jobs.** `job_get`/`job_cancel` are the gateway's own jobs (run, export, inference). A tool run is not one of them and has no job handle; it is stopped with `framework.toolRunAbort`.

**Proposed, not built: `history_apply` verb `editPast` `{editId, inputs: [{path, value}], alternatives: "new"|"overwrite"}`.** One job that runs the existing verbs in one view session (`historyEditBegin`, `Input` per value, `Accept`, `Finalize`, `Commit`), answers the guest's validation and replay problems as its preview, and `Exit`s on any refusal. Gateway only; schema, job progress and approval make it a task of its own, for after the wave.

**Search.** `capabilities_search` with `owner` naming a plugin now also answers `frameworkActions`: the framework actions matching the same query. A few of them exist only for apps with the matching surface.

## Coordinator decisions on history editing and tool runs (17:41; parse-checked, not compiled or run)

1. **`sessions` state part** (guest, set 2 next round): `sessions/apply.py`. Read only: the past-edit session (stage, draft value and problems, review, whether finalize/commit is possible, next verbs) and up to 16 tool runs (run, tool, status, progress, next verbs). `view_get` shows it as facet `sessions`. No guest-side test.
2. **Whole-document load:** `historyEditFinalize`/`Commit` cannot return one. Nothing under `⏪️time-travel` emits `Effect::LoadDocument`; the commit is a supersession transition published into the store. So the view session does not refuse it and no routing change is needed (by search, not run). Still unproven: that saving the folder document afterwards never trips the shortened-history guard (a supersession appends, so it should not).
3. **Route fix and `frameworkActions`:** `route-search/apply.py`.
4. **`history_apply` `editPast`** (live only, for after set 2): `{editId, opIndex?, inputs: [{path, value}], name, expectedRevision}` → begin, input, accept, finalize, commit in the view session, reading the `sessions` part between; every refusal exits the session and answers a typed `reason` with the session (`input-refused`, `replay-blocked`, `session-open`, `not-editable`, `not-committed`). It always keeps a new alternative: overwriting stays with `historyEditCommit` and its approval, so `editPast` needs none. It has no progress report of its own yet and no preview-only mode. Laws over `⏪️edit-past/🧪️tests/🧫️fixtures/edit-past.json` run the drive against a scripted guest; nothing runs it against a real one.

## Past-edit commit against the containment check (17:44; read from code, nothing run)

**The check** (`keeps_history`, `🧩️artifact-app-frames`): every stored edit and transition unchanged and in order, compared as whole records; only the last edit may differ, and only by appended operations (its inverse is not compared).

| operation | how it is recorded | verdict |
|---|---|---|
| `historyEditCommit` overwrite | one appended `Supersede` transition (`author_slotted_supersession`, `🏪️store/…/↩️supersede-undo-redo-and-backbone-pump`) **and** the replay's rebased inverses are written into the stored edits in place (`take_report_replay`, `🖱️store-cursor-operations`: `std::mem::replace(&mut *edit.inverse, inverse)`) | **can be refused** |
| `historyEditCommit` new alternative | pending-edit checkpoint, `Branch`, scoped `Supersede` appended (`author_head_alternative`), and the same in-place inverse rewrite | **can be refused** |
| merge/backbone replay | the same rewrite (`🧳️bundle`, `🛰️history-lane-commands-and-outbound`) | same risk on every saved merge |
| `revertToCommand` | no supersession replay; by reading it does not rewrite records (not traced to the end) | passes, unproven |
| coalescing | operations are appended to the tail edit (`📬️store-owners-batch-fold-and-history`) | passes while the amended edit is the last one |

**Narrowed by the performance agent (by reading):** the save tries the records path first, which appends only new records, so an older rebased inverse reaches the gateway only when the last stored record changed too (the overlap compares whole records) and the save falls back to a full print. So the refusal needs a rebased inverse on the last edit (or a full print for another reason) **and** one on an older edit; once it happens, every later save of that document repeats it. The fix belongs in the store agent's composition file (`history_edit_from_edit` / `print_history_records_from`).

The print takes `edit.inverse` as it is (`history_edit_from_edit`), so when a replay rebases the inverse of any edit but the last, the printed record differs from the stored one and the gateway answers `document.history-mismatch` after the user confirmed: the change stays in the guest and is not saved. It rebases exactly when a later operation's undo depends on the state the edit changed.

**It needs guest (store engine) code; the check must not be loosened.** The stored record must keep the inverse it was authored with; the rebased inverse is derived from the forwards and the transitions and belongs to the live projection only. Two ways: (a) the store keeps the authored inverse when it first rebases and prints that (print-only change, three rewrite sites, plus its close/retirement accounting); (b) the rebased inverses live in a side table that undo reads, and records are never touched (cleaner, larger). Both need one thing checked first: that loading a pair with a supersession rebases again in memory, otherwise undo after a reopen would use the authored inverse. I have not written either: it is native ownership code in the store engine, which I cannot compile here; it belongs with the store agent or needs a build loop.

**Law:** `edit-past-law.mjs` (live, over the built gateway and note model): two blocks, withdraw the first, commit as a new alternative, restart, the change is there and every old edit is still in the log. Written, syntax-checked, not run; it needs `route-search` and `sessions`. The overwrite way needs a human approval and is not in it.

## Integration round 18:12
Fixed `walked_tree_targets` (E0061/E0308: missing `snapshot_read` argument and `.await` on `ArtifactView::with_render_context`) live and in `tree-walk/apply.py`, which also repairs an already applied copy. Rehearsed on a scratch clone; not compiled yet.

## While gateway and note build (18:40)

- `targets/apply.py live` and `sessions/apply.py --root <repo>` applied to the live tree (both were copy-only; parse-checked).
- `editPast` for the copy: `python3 edit-past/apply.py` after take-set 2 (10 hunks, 3 new files, gateway only; `--check` afterwards). Rehearsed on a clone of the copy, second run writes nothing; not compiled. Fixtures gained the `editPast` rows the approval and verb-table laws require. Laws: `semio-os-mcp-workspace` tests, live `edit-past-law.mjs`. Schema mirrors must be regenerated from the gateway that has it.
- Native wgpu shell: `sh shells-wgpu.sh 2` (build turn for `semio-wgpu-native` and the offer admission tests, then outside the turn the 65 `ui_command` checks with the set's gateway, catalog and note component). Changes against the old driver: build needs `NATIVE_FIRST=1`; the bridge is already in the copy (`apply-native-bridge.py` not needed); the shell exits on environment names containing TOKEN, SESSION, CREDENTIAL and the like, so it gets a minimal environment; it needs a plugin-modules folder (`runtime.json`, component, descriptor), staged from the set (`--modules-only` checked on set 1). Byte-payload text form, targets and tree walk do not touch this path. Not run; build and run duration unmeasured. It opens a window; no permission dialog is expected (dials 127.0.0.1 only, no capture); behaviour with a locked or sleeping display is unknown.
- React with the real note plugin: not possible without a build. It needs the browser activation of the note component (repo graph: component model, transpile and materialise, activation receipt `sessions/note`), then `serve-note.mjs` and `ui-live-react.mjs`. That compiles Rust and takes a build slot, so it does not fit beside the plugin wave. The native run above exercises the real plugin without it.
- Ended by process id: the parked `targets-check.sh` (44999) and the obsolete `shells-native-bridge.sh` waiter (17094).

## Interpreter speed (22:30)

- (a)+performance list: `gateway-request/tuned` (trial rows of the profile constraints); compare with `gateway-tuned-compare.sh`, adopt from 5 %.
- (b)+(c): in the clone `.cache/native-mcp/interp-src` and `interp/apply.py` (fused sequences, one countdown, inlined memory move, fixture `interp/burst-fusion.json`). Parse-checked only.
- Checks: `check-request/30-interp-laws`, `30-interp-runtime-laws`, `31-interp-bench-before`, `31-interp-bench-z-after` (the two clones carry opt-level 3 rows for the interpreter in their root manifest, because the check turn builds the plain test profile). `interp/fleet-bench.sh` runs beside them; delete the requests if it finishes first. 31 runs as two turns, so their rates are only roughly comparable under load.
- When green: `sh interp/queue-gateway.sh`.

## Red gateway test builds (23:03)

- `semio-os-mcp`: fixture path of the framework-actions test corrected (`gateway-test-fix/apply.py`, live and clone `gatewaytest-src`, `--check`; `route-search/apply.py` carries the corrected line).
- `guest-document-codec`, `folder-pair`: live already has the finished split (own `extern crate`, the codec and compiled-components crates as dependencies). The build copy is half split: their sources are still mounted by `plugin-runtime` and `plugin-artifact-channel`, so the standalone packages cannot compile there and their tests run in the parent test build. Not ported into a clone.
- Checks: `check-request/01-gateway-tests` (`semio-os-mcp`), `02-plugin-runtime-tests`. The head laws are in the `semio-os-mcp` tests. `a_stored_head_or_an_appended_save_reloads_nothing` is `--ignored`, which a check request cannot pass: run it with `model-laws.py`.
- Fleet (checks and interpreter benchmark) is blocked: macOS holds the shared fleet store behind a network-volume consent prompt. Loops stopped; restart `interp/fleet-bench.sh` and `gateway-test-fix/fleet-check.sh` once a person has answered it.

## First full live editor run, draw 36/50 (24 Dec 02:00)

| # | Finding | Shared? | State |
|---|---|---|---|
| 1 | `addLayer` (also in action-cancel, clipboard): the guest trapped on `unreachable` 79 M fuel into the turn (panic, abort or failed allocation; 555 MB copied by memory.grow). The interpreter called it "no admitted original physical execution plan". | message: every editor; the trap: draw until shown otherwise | message fixed (`shared-faults/apply.py`, names function and callers); the trap itself needs the run on `gateway-shared-faults` |
| 1b | `importSvg`: `interactive-job.agent-lane-uncarried`, a file request an agent cannot carry: declared honest answer, not a defect of this run | every file-picking action | open: declare it shell-only or take bytes as argument |
| 2 | `combineBoolean`, `setActiveExample` INTERNAL: a plugin's own refusal (`Fault::from` = `app.message`, `drawing.example.unknown`) was mapped to INTERNAL | every editor | fixed in the gateway: PRECONDITION_FAILED, `.unknown` NOT_FOUND. An unknown layer id in `combineBoolean` still answers PRECONDITION_FAILED (the copy's draw checks the count first) |
| 3 | 20 "unpublished" actions: the harness read the hub descriptor of the LIVE source, the model is built from the copy, which lacks them (all 20; over 50 descriptors only draw 30 and layout 2 differ) | harness | harness reads the built model's descriptor |
| 4 | `setCamera` "missing field `camera`": 14 editors declare `setCamera` with no arguments (bim, block3d, cad, draw, gismap, gisterrain, lowpoly, note, puzzle2d/3d/5d, remodeling, shooting, writer), so no agent can know the argument; fem2d, fem3d, process3d declare `camera` | 14 editors | open: guest manifests, second plugin build |
| 5 | `typed`: the harness validated a deferred answer (`status: RUNNING`) against the result schema; the served `outputSchema` admits it | harness | fixed; the job's result is validated instead |

Gateway: `shared-faults/apply.py` (`--check`) in live and `gateway-src`, built with `gateway-next.sh shared-faults`. Parse-checked only.

## 02:40 `addLayer` and declared arguments

- `addLayer` on a fresh drawing succeeds on `gateway-shared-faults` (action_prepare 36 s): the trap needs the state the harness had built up (the second attempt ran 149 s before it trapped). Not reproduced, function not named; the built component carries no function names.
- Arguments: see rows 5 and 6 of `second-build.md`. False hits sorted out by the law: optional fields, the flow evaluation reply verbs, picked file content and host clock readings (`args-law/exemptions.json`, each with a reason).
- Not done: the law as a repository test, the `file` argument.

## 02:45 declared arguments complete in `second-src`; law written

- Order for the clone and later live: `args-declare/apply.py`, `camera-args/apply.py`, `args-law/install.py`. In `second-src` both the script law and the repository test (bun) are green; live stays at 130 violations until the scripts run there.
- Most of the "44 left" were false hits: the args bridge reads the field under another name (`exemptions.json` `bridged`) or fills it (`optional`). Real ones declared by hand: the three bim export verbs, `process3d addStep`, generation3d (declared through `command_args`, which the law now reads).
- The law reads source text: a match arm `"<action>" => vec![ActionArgDef…]` anywhere in the plugin counts as a declaration. It does not prove a published schema; compare with the descriptors after the second build.
- `addLayer` trap: full-run sequence on `gateway-shared-faults` running (`🗑️generated/trap/sequence.log`, results in `G/live-only`).
- `file` argument (item 4): not written.

## 02:55

- `file` argument, gateway route: `file-argument/apply.py` in live and `second-src` (parse-checked); law `check-request/05-file-argument-law`; not in `gateway-src` until green. It acts on the command that declares the file drop port; the picking action (e.g. `importSvg`) is not yet mapped to it.
- `addLayer` sequence repeated on `kept-models/gateway-set2-succession` (the run on `gateway-shared-faults` was stopped): `🗑️generated/trap/sequence.log`.
- Night harness: `live-night.py` calls the current `all-editors.mjs` with `--models`, so later plugins read the built model's descriptor.

## `addLayer` sequence on `gateway-set2-succession` (02:50)

- `addLayer` prepares and invokes there: it does not trap after the whole sequence.
- The guest trap happens in `clipboard`: the first `action_invoke` of a clipboard verb, after its prepare succeeded, 0.3 s in (`Core instruction has no admitted original physical execution plan` = the `unreachable` arm of this older gateway; function not named).
- Next: run `all-editors.mjs … --only create,clipboard s.draw.drawing` (or `trap/probe.mjs` extended with a copy) on the next combined gateway, whose message names function and callers.

## Norm print (07:45): the 117 s is paid once per gateway process, not per print

| `gateway-final-trace-2` | note | en1990 |
|---|---|---|
| artifact_create | 9.8 s (second: 9.5 s) | 13.6 s (second: 11.7 s) |
| first artifact_state | 4.2 s (9.5 s in an earlier run) | 104.4 s (earlier run: not waited out) |
| later artifact_state, also of a second document | 0.8 to 0.9 s | 1.0 to 1.1 s |

- Native (unoptimised): record layout 0.1 ms, layout hash 0.4 ms, pack encode 1 ms, decode 0.7 ms, print 0.3 ms. The print is not the cost; `layout-cache` not applied.
- Reading (mine and the performance agent's): the first codec call of a compiled component assembles the codec origin (instantiate + pack-schema-hash, which runs ensure() for the whole plugin) and later calls clone it. So the first print pays the assembly; artifact_create does not (13.6 s without it), which is why create and print differ.
- Correction, host only: assemble the codec origin when the component is loaded or with the first create, in the background, or start it from the initialised image the actor already has (performance agent). Open: why the assembly takes about 100 s when the actor's start of the same plugin takes about 10 s.
- Lead for that difference, not verified: the compiled component carries a prepared actor image (`OwnedCompiledGuest.actor_preparation`, `preparedActor` in the location manifest; the actor starts from it), but `assemble_codec_origin` calls `owned.artifact.instantiate()` and ignores it. If the image already holds the built plugin, restoring it for the codec origin is a host-only correction; to check: whether `ensure()` is a no-op in an instance restored from that image.

## Codec origin from the packed actor image (`codec-image/apply.py`)
- Cause confirmed by reading: actors open from the prepared image (`CoreInstanceOpening::advance_prepared`, `ensure()` already ran at build time); `assemble_codec_origin` called `artifact.instantiate()` and ran the whole initialisation again. The gateway attaches the image to the same compiled guest the codec uses (`compiled-components`: retained image restored, else prepared in process).
- Correction (host only): the origin is instantiated from that image; without one it stays as before. Applied to `gateway-src`, not to the live tree yet. Parse-checked only.
- Law in `owned_instance_open_tests`: genesis, print, apply-ops, replay, describe equal from both origins; packed assembly needs less fuel; clones share no memory; a faulted clone leaves the origin intact. Requested: `check-later/07-codec-image-laws.json`. Not run.
- Memory: unchanged from before (the image plus one origin). Dropping the origin and cloning the image per call would save that copy; not done, because anything the first call builds lazily would then be rebuilt on every call (not measured).
- Who paid the set-up first (once per component and gateway process): every codec call (print, genesis, apply-ops, replay, pack-schema hash, SQLite schema/export/import, snapshot export/import). Actor turns never did.
- Open: en1990 first `artifact_state` under 5 s needs a gateway built with this and `norm-print/codec-times.mjs`.

## Open bugs named on `gateway-final-trace-2` (24 Dec 07:50)

| Bug | Side | State |
|---|---|---|
| draw clipboard trap | guest, verb `copy` (first `action_invoke` of the check) | functions 532468 ← [532375, 532344, 532353, 532320, 532350, 532339, 532335, 532334, 532356, 532611, 442097, 402466]; the component has no name section. Not the 512 MiB ceiling: memory 364..8192 pages, gateway RSS rose 414 → 438 MB in the trapping turn (`trap/rss.py`). Ledger `memory.grow` 888 / 556 MB is cumulative since instance start. Panic or one refused allocation: not yet known, the gateway dropped what the guest printed |
| draw `patchLayers` ABORTED | harness | not a server answer: `all-editors.mjs` writes it before it drives an action and it stays when the run is killed; the last full run has `patchLayers` ok/ok. Now carries that reason |
| norm inferences "native turn capacity exceeds address space" | guest (wasm32) | still fails. `unbounded_totals` grants 2^53-1; `turn::maximum` refused any grant above `isize::MAX`. The live tree already cuts it; `final-src` does not: `live-guest-fixes/apply.py` |
| norm export "native encoder requires its original construction recipient" | guest | still fails. The component snapshot authority lent no recipient; live does, `final-src` does not: same script |

- `guest-printed/apply.py` (host): a failed guest turn's message ends with what the guest printed (panic line, `memory allocation of N bytes failed`). Applied to `gateway-src` with `live-guest-fixes`; laws requested `check-later/00-j`, `00-k`, `00-l`. Parse-checked only (live-guest files copied from the live tree, not compiled here).
- `final-source.sh` needs one step: `step live-guest-fixes $P "$T/live-guest-fixes/apply.py" --root "$F" --from /Users/ueli/Documents/semio`.

## Final merge rehearsed against the current live tree (24 Dec, copy of 🧰️framework, ✏️s, 🌎️hub; live untouched)

Every step: `--check`, apply, `--check`, in the order of `final-source.sh`, then the host scripts. "live changed" = the live file differs from `gateway-src` where the script writes. Nothing here is compiled.

| Script | Kind | Result on live | Live changed there | Owner | Needed |
|---|---|---|---|---|---|
| decode-work-demand, runtime-ledger, runtime-batch, runtime-stall, displaced-batch, head-alternative, combine-ids, file-argument, shared-faults, runtime-fold (v2), draw-vector-export, history-listed, codec-deadline, media-refusal, host-awake | both | already in live (media-refusal, host-awake only touch `Cargo.lock`) | – | – | skip |
| decode-batch | guest | applies | maintenance ladder (20 lines) | store | apply before the build; live's replay-batch (already applied) is another phase, not a duplicate |
| load-trace | guest | applies | same file | store | do **not** apply: diagnostic |
| small-error | guest | applies (27 hunks) | 5 files, small | performance | apply |
| codec-burst | guest | applies | none | performance | only after the old/new byte comparison is equal |
| digest-bulk | guest | applies | ledger digest (15 lines) | jobs | apply |
| turn-length | guest | applies | quiet-slice turn | performance | apply |
| args-declare | guest | applies (146 actions) | 17 manifests | gateway | now 153 actions: 14 new labels, `integerList`, `vector3List` |
| camera-args | guest | applies | 12 manifests | gateway | none |
| args-declare-more | guest | **failed** (text anchors) | generation2d, sequence, cad, remodeling, raster | gateway | **corrected**: places by verb (49 placed, 12 held, 0 open); raster `applyFilter` row removed, live takes `params`, not `amount`, and args-declare declares it |
| args-law | repo test | applies | – | gateway | install with the declarations |
| pickers | guest | 5 of 6; `importSvg` no anchor | 5 manifests | gateway | **corrected**: the command is gone in live, row is skipped |
| load-fix | – | script does not exist | – | store | drop the line |
| stable-revision/guest.py | guest | **refuses**: no `history_facts` in any tree | – | store | cannot be in the build until the store has it |
| stable-revision/host.py | host | applies | artifact-history | store | works without the guest half (`content` optional); changes `revertToCommand` to `editId`/`transitionId` |
| gateway-window | host | applies | history laws, dispatch | store | **hold**: needs design B, not in live (load-window, head-v2, sparse-window anchors hold but are not applied; window-guest and history-damage anchors **fail**) |
| codec-image, guest-printed | host | apply | small | gateway | after laws `00-i`, `00-k` |

Declared-argument law on live: 162 violations in 19 editors without the scripts, **1** after args-declare + camera-args + args-declare-more (`architect importProgram name`: its payload is declared in `command_args`, no file picker).

For the store agent: `window-guest/apply.py` anchor `pub before: [u8; 32],\n    pub links: Vec<HistoryHeadLink>,` in `🏪️store/🚪️io/📝️text/📇️head/🦀️.rs` (check head-v2 is applied first); `history-damage/apply.py` anchor `#[path="🪟️window/🦀️.rs"]` in `📜️history` (comes with sparse-window). Both may only be an order dependency; not tested in sequence.

## Night failures against live (by reading)
- draw export "requires a scene": gone (`prepare_vector_plan` is in live).
- missing `setCamera` / undeclared arguments: **still there in live** until the three argument scripts run.
- reopen, note ("retirement work quote was not admitted"): fold v2 is in live; reopen, draw (a `[null,false]` row lost): history-listed is in live. Neither re-run.
- capabilities, draw (20 declared, not published): the verbs checked are in live source and descriptor; the run used an older component. Not re-run.
- norm export and inferences: gone (live has both corrections).

## Several writers on one folder (`folder-writers/apply.py`, host only)
Causes: every writer used `try_lock` on the log (instant "writer busy"); a save compared against the bound baseline, which nothing ever refreshed, and a refused save left the unsaved edit in the guest, so every later save failed too.

- Log lock (every native writer, the person's native shell included): waits up to 10 s with growing pauses.
- Gateway: one turn per document (`.semio/turns/<sha256>`), held from reading the stored record over the guest turn to the save, at most 30 s, given up on cancel. Then `folder.writer-busy` (PRECONDITION_FAILED, retryable, nothing applied).
- Before a command the gateway takes what others stored into the binding; the guest reloads it. A command that would mutate and finds news answers `folder.changed` (REVISION_CONFLICT, retryable, nothing applied); the next call works. Reads go on. A save refused all the same now drops the unsaved state.
- Taking up is a **full reload**, not append-and-fold: the guest channel has no way to feed folder records in as remote operations (the hub path has). Follow-up with real cost on long histories.
- Network share: `File::try_lock` is `flock` (macOS, Linux) and `LockFileEx` (Windows), advisory on Unix. A dead process's lock is freed by the system, so there is no stale lock to break. Over SMB or NFS it depends on the server and mount options (NFS `nolock` keeps locks per machine); not tested. The compare before the append then only protects writers of one machine.
- **Third writer, the browser shell's dev server** (`folder-gate/apply.py`): it now appends under the writer gate `.semio/events.lock`, which every native writer holds too (save, head records, fold, blob batch). No native writer it could hand a record to exists, so it takes the lock through the repository's TypeScript physical lock (`preparePersistentPhysicalLockV1`, `flock` / `LockFileEx` over Bun FFI); under a runtime without file locks the append is refused, never made unlocked. Checked here with Bun: 50 appends give 50 whole records, and the script writer waits while a Python `flock` holds the gate. Law (`folder_gate_laws`, native and script writer, 1,000 records each, all whole and in order) queued, not run.
- **Undo and redo** (`undo-other-writers/apply.py`, host only): `history_apply` `undo`/`redo` take what this session made and what stood in the document when it opened it; an edit another writer added since is left alone, with `other-writers-edit` (EN, DE) naming `editId` and `entrySeq` and pointing to `revertToCommand`. The answer carries `editId`, the edit taken. `history_undo` with a token undoes its own transaction and needs no guard. Not covered: a transaction of several edits is judged by its last one. Laws (`other_writer_laws`): alone, after reopen, another's edit on top, own on top of another's, redo after another's edit, redo of another's edit.
- **Reload on another writer's edit:** accepted for now (decision); it becomes cheap with design B.
- **Network share, what must be true of the mount:** a lock taken on one machine must be seen by the others (SMB: the server grants byte-range locks and the client does not cache them locally, so no `nobrl`; NFS: locking goes to the server, so no `nolock` or `local_lock=`), a write and `fsync` must be visible to the next lock holder (close-to-open or stronger consistency), and rename over an existing file must be atomic. Where one of these fails, two machines can still append at once. Not tested.
- Laws (store): `folder_writer_laws`, cases in `🧫️fixtures/🤝️writers.json` (concurrent, busy, cancelled, other document, holder process dies, save waits, stale baseline writes nothing), row `folder-writers` in `batch-3.json`. Not yet: a two-gateway law with a real guest (alternating, undo); the editors agent's live writer test covers it on the next gateway.

- Follow-up: `semio-os-mcp-plugin-runtime` needs about 3,900 MB to compile (opt-level 1, debug off) and stops fleet workers; find the large part (a huge generic future or the catalog table) and split the crate.

## Why `semio-os-mcp-plugin-runtime` stops a fleet worker (24 Dec, `undo-other-writers-161149`)
- Worker rustc line: `-C opt-level=1 -C embed-bitcode=no -Z embed-metadata=no -Z threads=0`, no `-C debuginfo`, no `codegen-units` (default), nothing instrumented. The same as this Mac, whose builds read the live tree's `.cargo/config.toml`.
- The source copy (16:06) held my clone profile change and the line still says `opt-level=1`: a clone's `.cargo/config.toml` does not reach the worker's compile. The change is reverted.
- The 9,875 MB is the whole local unit (sidecar with everything below it, two Cargo jobs, each rustc with `-Z threads=0`), over its 4,000 MB grant; rustc for this crate then got SIGTERM. It is not a measurement of the crate alone; this Mac measured 3,893 MB for it (profile `live`).
- The crate's own source is small (21 files, 3,834 lines, 239 KB; 5 `async fn`, 19 `include_*!`, no catalog table, no large match) and its rlib is 364 MB: the size is generic code instantiated here, which the profile comment names ("native turn decoding specializes its generic record machines in the plugin runtime"). Which instantiations dominate is not measured, so no split is proposed yet. Next step: `-Z self-profile` / `-Z time-passes` or `cargo llvm-lines` on this crate alone when the queue has room.

## Export paging (`export-paged/apply.py`, gateway only; 25 December)
- `artifact_export`: up to 131,072 bytes whole as before; larger: `contentBytes`, `sha256`, `mediaType` (`class/form` from the app's descriptor; `mimeType` stays null), the first page (131,070 bytes, so a file above the limit is never answered whole) and `content.pages` (`resource` `semio://result/file-<sha256>/{page}`, counts, `base64`). Each page is read as its own untrusted envelope. Schema changed in Rust, JSON and TypeScript. Answer text EN and DE; inputs unchanged.
- "An edit in between": pages are the retained bytes of that export, so an edit cannot mix two states; the old resource keeps serving the old bytes and a new export has a new hash. There is no refusal for it: a page read names no document revision. Another session, a page past the end and an unknown export are refused by name. The oldest results are dropped past 512 MiB, then the refusal says to read the answer again.
- No existing way for an agent to write an export to a file was found, so the answer names none.
- Laws `file_answer_laws` in the small wire crate (cases with hashes from Python `hashlib`), rows `export-paging` and `export-paging-gateway` (check of `semio-os-mcp-tools-gateway` with its tests) in `batch-3.json`, both from `preview-src` (the change was also written to the frozen `gateway-src`, which is no longer offered). Both green; in `live-next` since 25 December 05:41 (`merge-state.md`).
