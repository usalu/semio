# Final live test of every editor kind

Run: `python3 live-final.py <gateway> <catalog> [<models folder>]` (detached). It starts each plugin as soon as its model exists under `<models>` (`<plugin>-lean` or `<plugin>`), one harness and one gateway at a time, waits for 4 GiB of reclaimable memory, keeps every result also in `.cache/native-mcp/safety/live-results/final/`, and goes on after a restart without repeating or losing a check (`.cache/native-mcp/safety/live-final.txt`, one line per plugin). No third-party package is needed. The harness never approves anything. It ends when every plugin is done, or six hours after the last new model, naming those without one.

**Before the start:** `<catalog>` must list all 50 roster plugins (the script refuses otherwise). The generated catalog of the live tree and of `live-next` lists **note only** (a local-test build), and `.cache/native-mcp/sets/2/catalog` is of the frozen line: the plugin build has to publish a full catalog from the source it builds.

**Against `live-next` (Dec 24, descriptors and manifests):** the same 100 kinds, none new, none missing; 49 plugin packages plus the extension `playbook-module-procedural` = the 50 of the roster. `s.process.process3d` and `s.sourcing.curation` are declared by their own plugin and by `demonstrator`; the roster tests them under their own plugin.

## Production-ready, per kind

A kind is production-ready when every check below is `pass`, or `n/a` for the stated reason. `fail`, `budget`, `approval` (outside the approval check) and `not-run` are not ready.

| Goal item | Check(s) | Pass criterion |
|---|---|---|
| UI: windows | `every-window`, `windows`, `camera`, `selection`, `ui-state` | every declared window kind is named by view_get; the active window can be applied; camera and selection change and read back |
| UI: commands | `ui-command`, `capabilities`, `actions` | every declared agent action and command is published and driven; none unpublished, unhandled or internal |
| UI: valid arguments | `valid-arguments` | every driven action accepts arguments made from its own published schema (element ids taken from the document) |
| UI: surfaces | `ui-surface`, `context`, `conversation`, `job` | each call answers, or refuses with a typed reason (headless: see gaps) |
| State | `document-json`, `document-dsl`, `schema`, `config`, `windowConfigs`, `children`, `conflicts`, `draft` | each facet answers or names why it has none |
| Artifact: create, read | `create`, `open`, `snapshot`, `seed` | a document is created and opened; the repository's example of the kind loads |
| Artifact: change | `action`, `subscription`, `action-cancel`, `transaction`, `undo-token`, `clipboard`, `history-edit` | the document changes and only when invoked; a subscriber is told |
| Artifact: validate, export, import | `validate`, `export`, `import` | a schema is named; every listed format exports; an export imports to the same content |
| History | `history-get`, `undo`, `redo`, `checkpoint`, `alternative`, `checkout`, `history-filter`, `revert`, `restore`, `conflict-resolve` | each verb changes exactly what it says |
| Reopen | `reopen`, `stable-revision`, `durability`, `durability-end` | after close, timeout and gateway restart: same content, rows and revision |
| Inference | `inferences`, `inference-job`, `tool-runs` | every declared inference runs to a proposal; a job is followed and cancelled |
| Approvals | `approval` | a destructive or external action waits for a human and changes nothing; the harness never approves |
| Refusals | `refusal`, `unknown-id` | unknown action, wrong arguments, stale revision, unknown element: each refused with a code and a reason |
| Time | `time-limits` | see below |
| Shapes | `typed` | every answer fits its published output schema |

## Time limits (proposal, seconds, worst call of the kind)

| Call | Limit | Measured tonight (note, batch build) |
|---|---|---|
| artifact_create, artifact_open | 10 | create 9.8 |
| history_get (includes a cold open) | 10 | 8.5 (0 edits), 10.2 (1), 39 (7), 355 (32) |
| artifact_state, artifact_snapshot, view_get, capabilities_* | 2 | state 0.8–6 (cold), snapshot 0.7 |
| action_prepare, action_invoke | 3 | 3.0, 0.6 |
| history_apply (undo, redo) | 5 | 5.0–7.2 |
| artifact_export / validate | 10 / 5 | not measured |

The note does not meet them beyond 1 edit, nor for undo and the first state read.

## Live laws beside the per-kind run

`live-laws/writers.mjs <gateway>` and `live-laws/approval.mjs <gateway>` (env `SOAK_MODELS`, `SOAK_CATALOG`; the models must hold note) work only on documents they create in fresh folders below the system's temporary directory. `approval.mjs` is the one client of the ticket that answers an approval request (it tests the product's own flow); it is started by hand, never by `all-editors.mjs`, `live-final.py` or any configuration a person uses, and the harness still never approves.

Result of Dec 24, note (batch model), gateway-final-trace-2:

| Case | Expected | Seen |
|---|---|---|
| two edits prepared on one revision | one refused with reason | pass: REVISION_CONFLICT with both cursors |
| two gateways, one folder, invoked at once | no lost edit, clear refusal | no lost edit; refusal is `INTERNAL` ("folder event writer busy") — **fail** |
| two gateways taking turns | no lost edit, clear refusal or both present | no lost edit; 2 of 4 refused, `INTERNAL` ("persisted artifact changed; reopen…") — **fail**: the session does not take up the other writer's edit and the code is not a conflict |
| same history, one undo takes one edit | yes | pass |
| approval: yes | done | pass |
| approval: no | refused with reason | pass: PERMISSION_DENIED, "a human denied approval" |
| approval: no answer | refused | pass: APPROVAL_REQUIRED after 120 s (the message does not say the question timed out) |
| client without elicitation | never silent | pass: APPROVAL_REQUIRED |

Not covered: two MCP clients on one gateway process (stdio serves one client; it needs the HTTP transport with its authentication), writers on a hub document.

## Real surfaces: what must be seen in the React shell (not covered headless)

With a real note plugin on the dev server, in the Browser pane, the MCP server attached to the running shell:

1. `ui_focus` / `ui_command` opens or focuses the note window: the window is visible and active; `view_get` names it.
2. `action_invoke` addBlock by MCP: the block appears in the window without a reload; `deleteBlock` removes it after the approval dialog was answered by a person.
3. A block typed or moved in the window: `artifact_state` (document) shows it and `history_get` has one more row authored by the person.
4. Selection both ways: selecting in the window shows in `view_get`; `view_apply` select by MCP highlights in the window.
5. Undo both ways: undo in the window changes `artifact_state` and takes only the person's edit; `history_apply` undo by MCP changes the window and takes only the agent's edit.
6. `ui_reveal` and `ui_dialog_open` show what they name, or refuse with a reason.

Scripts to start from: `ui-live-react.mjs`, `ui-live-common.mjs`.

## Sample content of the 11 kinds without an example

The `seed` check now builds it with the kind's own actions; none of it has run live (only note is built).

| Kind | Built by |
|---|---|
| s.lowpoly.lowpoly | `addPrimitive` box |
| s.stdio.pdf | `insert-page` 595×842 |
| s.stdio.xlsx | `add-worksheet`, `set-cell` |
| s.stdio.binary, deflate, docx, epw, idml, pptx, zip | `insertSnapshotValue`: one more entry (a copy of the first) in the first list of the document's JSON; `n/a` with that reason if a new document has no list |
| s.playbook.procedural | nothing to build with: its only mutating actions export and import solid geometry; needs a geometry fixture |

## What the run has to work with (descriptors, all 100 kinds)

Dry run over all 100 kinds (published input schemas, repository's validator): every call fits; 89 kinds get sample content (70 by `setActiveExample`, 19 by creating with the plugin's example of their kind), 11 have none: lowpoly, playbook procedural, 9 stdio formats (their `import` check works from the export instead). The dry stand-in server says nothing about pass or fail.

| kind | plugin | examples loadable | export formats | import formats | inferences | destructive actions |
|---|---|---|---|---|---|---|
| s.animate.presentation | animate | 1 | 0 | 0 | 0 | 9 |
| s.architect.program | architect | 1 | 0 | 0 | 0 | 7 |
| s.bim.model | bim | 0 | 1 | 1 | 0 | 3 |
| s.block.block2d | block | 6 | 0 | 0 | 0 | 5 |
| s.block.block3d | block | 6 | 0 | 0 | 0 | 5 |
| s.block.block5d | block | 6 | 0 | 0 | 0 | 4 |
| s.cad.cad | cad | 2 | 0 | 1 | 1 | 8 |
| s.dag.dag | dag | 1 | 0 | 0 | 0 | 3 |
| s.demonstrator.playground | demonstrator | 4 | 0 | 0 | 0 | 2 |
| s.draw.drawing | draw | 2 | 0 | 0 | 0 | 9 |
| s.energy.model | energy | 15 | 1 | 1 | 0 | 41 |
| s.fem.fem2d | fem | 4 | 0 | 0 | 0 | 2 |
| s.fem.fem3d | fem | 4 | 0 | 0 | 0 | 2 |
| s.flow.flow | flow | 1 | 0 | 0 | 0 | 4 |
| s.forms.forms | forms | 1 | 0 | 0 | 0 | 7 |
| s.gis.gismap | gis | 2 | 7 | 4 | 1 | 2 |
| s.gis.gisterrain | gis | 2 | 0 | 0 | 0 | 1 |
| s.imperative.procedure | imperative | 1 | 0 | 0 | 0 | 3 |
| s.layout.layout | layout | 0 | 8 | 7 | 0 | 3 |
| s.lowpoly.lowpoly | lowpoly | 0 | 8 | 8 | 0 | 6 |
| s.mathematical.equation | mathematical | 1 | 0 | 0 | 0 | 1 |
| s.norm-energy.din18599 | norm-energy | 0 | 0 | 0 | 0 | 1 |
| s.norm-eurocode-materials.en1995 | norm-eurocode-materials | 0 | 0 | 0 | 0 | 1 |
| s.norm-eurocode-materials.en1996 | norm-eurocode-materials | 0 | 0 | 0 | 0 | 1 |
| s.norm-eurocode-materials.en1999 | norm-eurocode-materials | 0 | 0 | 0 | 0 | 1 |
| s.norm-eurocode-structural.en1992 | norm-eurocode-structural | 0 | 0 | 0 | 0 | 1 |
| s.norm-eurocode-structural.en1993 | norm-eurocode-structural | 0 | 0 | 0 | 0 | 1 |
| s.norm-eurocode-structural.en1994 | norm-eurocode-structural | 0 | 0 | 0 | 0 | 1 |
| s.norm-eurocode.en1990 | norm-eurocode | 0 | 0 | 0 | 0 | 1 |
| s.norm-eurocode.en1991 | norm-eurocode | 0 | 0 | 0 | 0 | 1 |
| s.norm-eurocode.en1997 | norm-eurocode | 0 | 0 | 0 | 0 | 1 |
| s.norm-eurocode.en1998 | norm-eurocode | 0 | 0 | 0 | 0 | 1 |
| s.norm.din16798 | norm | 0 | 0 | 0 | 0 | 1 |
| s.norm.din4108 | norm | 0 | 0 | 0 | 0 | 1 |
| s.norm.iso16757 | norm | 0 | 0 | 0 | 0 | 1 |
| s.norm.vdi3805 | norm | 0 | 0 | 0 | 0 | 1 |
| s.note.note | note | 1 | 6 | 6 | 0 | 6 |
| s.playbook.playbook | playbook | 1 | 0 | 0 | 0 | 3 |
| s.playbook.procedural | playbook-module-procedural | 0 | 0 | 0 | 0 | 1 |
| s.procedural.generation2d | procedural | 10 | 0 | 0 | 0 | 5 |
| s.procedural.generation3d | procedural | 10 | 0 | 0 | 1 | 7 |
| s.process.process3d | process | 3 | 0 | 0 | 0 | 8 |
| s.puzzle.puzzle2d | puzzle | 7 | 0 | 0 | 0 | 8 |
| s.puzzle.puzzle3d | puzzle | 7 | 0 | 0 | 0 | 6 |
| s.puzzle.puzzle5d | puzzle | 7 | 0 | 0 | 0 | 6 |
| s.raster.raster | raster | 2 | 0 | 0 | 0 | 2 |
| s.reasoning.wires | reasoning | 1 | 0 | 0 | 0 | 2 |
| s.remodel.remodeling | remodel | 3 | 0 | 0 | 0 | 11 |
| s.sequence.sequence | sequence | 1 | 0 | 0 | 0 | 3 |
| s.shooting.shooting | shooting | 2 | 0 | 0 | 0 | 6 |
| s.sourcing.curation | sourcing | 1 | 1 | 1 | 0 | 3 |
| s.space.home | space | 0 | 0 | 0 | 0 | 1 |
| s.space.space | space | 0 | 0 | 0 | 0 | 4 |
| s.space.studio | space | 3 | 0 | 0 | 0 | 3 |
| s.stdio.avi | stdio-media | 4 | 1 | 1 | 0 | 5 |
| s.stdio.bcf | stdio-bim | 7 | 1 | 1 | 0 | 1 |
| s.stdio.binary | stdio-binary | 0 | 1 | 1 | 0 | 1 |
| s.stdio.bmp | stdio-image | 11 | 1 | 1 | 0 | 1 |
| s.stdio.csv | stdio-text | 8 | 1 | 1 | 0 | 1 |
| s.stdio.deflate | stdio-binary | 0 | 1 | 1 | 0 | 1 |
| s.stdio.docx | stdio-office | 0 | 1 | 1 | 0 | 3 |
| s.stdio.dwg | stdio-cad | 10 | 1 | 1 | 0 | 2 |
| s.stdio.dxf | stdio-cad | 10 | 1 | 1 | 0 | 1 |
| s.stdio.epw | stdio-binary | 0 | 1 | 1 | 0 | 1 |
| s.stdio.gif | stdio-image | 11 | 1 | 1 | 0 | 2 |
| s.stdio.gltf | stdio-mesh | 5 | 1 | 1 | 0 | 1 |
| s.stdio.html | stdio-text | 8 | 1 | 1 | 0 | 1 |
| s.stdio.idml | stdio-office | 0 | 1 | 1 | 0 | 1 |
| s.stdio.ifc | stdio-bim | 7 | 1 | 1 | 0 | 6 |
| s.stdio.jpg | stdio-image | 11 | 1 | 1 | 0 | 2 |
| s.stdio.json | stdio-text | 8 | 1 | 1 | 0 | 2 |
| s.stdio.las | stdio-mesh | 5 | 1 | 1 | 0 | 1 |
| s.stdio.md | stdio | 1 | 1 | 1 | 0 | 1 |
| s.stdio.mp3 | stdio-media | 4 | 1 | 1 | 0 | 5 |
| s.stdio.mp4 | stdio-media | 4 | 1 | 1 | 0 | 5 |
| s.stdio.obj | stdio-mesh | 5 | 1 | 1 | 0 | 1 |
| s.stdio.pdf | stdio-pdf | 0 | 1 | 1 | 0 | 10 |
| s.stdio.ply | stdio-mesh | 5 | 1 | 1 | 0 | 1 |
| s.stdio.png | stdio-image | 11 | 1 | 1 | 0 | 1 |
| s.stdio.pptx | stdio-office | 0 | 1 | 1 | 0 | 3 |
| s.stdio.semio | stdio-semio | 19 | 1 | 1 | 0 | 19 |
| s.stdio.step | stdio-cad | 10 | 1 | 1 | 0 | 7 |
| s.stdio.stl | stdio-mesh | 5 | 1 | 1 | 0 | 1 |
| s.stdio.svg | stdio-image | 11 | 1 | 1 | 0 | 3 |
| s.stdio.tiff | stdio-image | 11 | 1 | 1 | 0 | 2 |
| s.stdio.tsv | stdio-text | 8 | 1 | 1 | 0 | 1 |
| s.stdio.txt | stdio-text | 8 | 1 | 1 | 0 | 1 |
| s.stdio.wav | stdio-media | 4 | 1 | 1 | 0 | 5 |
| s.stdio.xlsx | stdio-office | 0 | 1 | 1 | 0 | 3 |
| s.stdio.xml | stdio-text | 8 | 1 | 1 | 0 | 2 |
| s.stdio.zip | stdio-binary | 0 | 1 | 1 | 0 | 2 |
| s.trinity.jack | trinity | 2 | 0 | 0 | 0 | 4 |
| s.trinity.rewriting | trinity | 2 | 0 | 0 | 0 | 5 |
| s.vcs.vcs | vcs | 1 | 0 | 0 | 0 | 1 |
| s.wfc.bitmap | wfc | 13 | 0 | 0 | 1 | 3 |
| s.wfc.grid2d | wfc | 13 | 0 | 0 | 1 | 3 |
| s.wfc.grid3d | wfc | 13 | 0 | 0 | 1 | 3 |
| s.wfc.wfc2d | wfc | 13 | 0 | 0 | 1 | 4 |
| s.wfc.wfc3d | wfc | 13 | 0 | 0 | 1 | 4 |
| s.writer.writer | writer | 1 | 0 | 0 | 0 | 4 |

no loadable example: 30 of 100 · no export format: 56 of 100 · no import format: 55 of 100 · no inference: 92 of 100 · no destructive action: 0 of 100

## Added on 24 December, 18:35 (from the audits before the freeze)

- Every state part through the gateway, per kind: `records`, `head`, `files`, `sessions`, `targets`; saving an already LOADED folder document (second edit and save) must work: that was broken by lost guest parts.
- Catalogue search by artifact kind: entries for conversions are written "Convert A to B" now and carry a kind only if source or target names the plugin; check that each kind still finds its exports and imports.
- Check-in of a document with a checkpoint, and opening such a document by replay (crash corrected in projection-retire).
- Two writers on one folder (gateway + gateway, gateway + browser shell).
- remodel: moving the time cursor moves editor, frames and report together.
- forms: import of a table (TSV, CSV, XLSX) and export back: rules, appearance, allowOther, rows, alt, stepCondition survive; losses are named.
- lowpoly: export and import carry no loss notices for now (author's change incomplete); process3d has them.

## Added 2026-12-25 02:32: a real file across the versions

**Step by hand: not in `live-final.py`.** It needs a gateway and note of 24 December beside those of this build.

The law a_head_of_an_unknown_fold_version builds its foreign head itself. Before the landing, in both directions:

1. Save a document with edits, a checkpoint and an undo (note, and one composed document) with the gateway and components of this build. Open the file with the gateway from before design B (the note build of 24 December, 15:11). Expect: same document, same history, no refusal; save there, and open it again here.
2. The same the other way round, with a file saved by the old gateway.

If the old reader refuses or shows another document, design B's guest half is taken out before the landing.

## Added 2026-12-25 05:00: history of a graph inside a composed document

**Step by hand: not in `live-final.py`.** It needs a composed document with a graph member and a supersede through the client.

In one of reasoning wires, dag, trinity rewriting or trinity jack (their graph is a semio graph member): move a node, change its label, then supersede the move through the MCP client: preview it, compare the shown state, commit, undo, redo, save, open again. Before the wire correction the preview and the commit were refused with "operation output payload extent exhausted" (by reading; the unit law graph-wire-green/-red compares only the encodings).
