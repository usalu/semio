# WFC production contract

One child session per artifact kind; the coordinator owns the engine, the component build, serving and the browser acceptance.

| Session | Artifact folder (under `✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/`) | Slot unit | Domain id |
| --- | --- | --- | --- |
| wfc-bitmap | `🖼️bitmap` | output pixel | `cell` |
| wfc-grid2d | `🔲️grid2d` | cell x,y | `cell` |
| wfc-wfc2d | `◻️2d` | graph slot | existing slot domain |
| wfc-grid3d | `🧱️grid3d` | cell x,y,z | `cell` |
| wfc-wfc3d | `🧊️3d` | graph slot | existing slot domain |

## What exists

- The fill tool runs `WfcJob` in bounded steps, publishes a tick per batch of visible changes and has framework pause, resume, step and abort.
- Pins (one tile per slot) and `initial_domains` in the engine. No artifact feeds `initial_domains` yet.
- wfc2d and wfc3d highlight the framework slot selection in the graph window. bitmap, grid2d and grid3d only have the artifact tree domain. No artifact has an inspector.

## Required behaviour, every artifact

1. **Watch it collapse.** While a run is live or paused, each open slot shows its number of remaining candidates (and a preview of them where there is room), the active slot, the propagation wave, contradictions and undone choices. Never by colour alone.
2. **Interrupt it.** Pause, resume, single step and cancel answer within one frame. Cancel leaves document and last committed solve untouched.
3. **Collapse by hand.** Select one or many slots, then:
   - *fully*: choose one tile (`pin`);
   - *partially*: keep a subset of tiles (`restrict`), new document content beside pins;
   - *collapse selected*: run the solver for the selected slots only, the rest stays open but consistent;
   - *release*: drop pins and restrictions of the selection;
   - *keep*: turn the shown assignment (partial or complete) into pins, for the selection or for everything. bitmap already has this as `pin-preview`/`pin-solution`.
4. **One selection.** All windows, the tree and the inspector use the same framework-owned interaction domain (`InteractionState`). Selecting anywhere highlights everywhere. No selection in config or document. Click, additive click and marquee where the surface supports it, plus keyboard.
5. **Inspector.** A Details panel tab (`FRAMEWORK_PANEL_TAB_INSPECTION_ID`; pattern: `📋️forms/…/📌️panels/🔍️inspection`). For slots: identity, state (open, pinned, restricted, masked, collapsed, contradiction), remaining candidates with media and weight, entropy, neighbours, and the actions of point 3. For several slots: the shared values and batch actions. For tiles, rules and edges: their editable fields. Without selection: problem and run summary.
6. **Handcrafted surface.** 2D artifacts are designed for 2D, 3D artifacts for 3D (occlusion, inner cells reachable through layers or slicing, ghosted candidates). Do not port one design to the other.
7. English and German for every text, no default language. Keyboard reachable, readable labels.
8. Event-sourced: every document change is a mutation with inverse, diff and codecs in every representation the artifact already has (Rust, TypeScript, JSON schema, GraphQL, protobuf, text, SQLite). One batch action is one undo step.

## Shared command names

`restrict-cells`, `release-cells`, `pin-cells`, `keep-preview`, `collapse-selected` (graph artifacts: `-slots`). Each needs a declaration, a `TOOL_JOB_IDS` row, a publication contract and a dispatch arm; `check-tool-declarations.py` in this folder checks the match. Fault notice codes need three segments or more and never start with `mutation.` or `app.command.`; `validate-notices.ts` checks them.

## Engine API (coordinator delivers in `⚙️engine`)

- `WfcJob::with_scope(self, scope: Option<Vec<NodeId>>) -> Self`: observes only these nodes, then completes. `Some(vec![])` only propagates, which gives the consistent candidates for the inspector without collapsing anything.
- `WfcJob::partial_assignment(&self) -> Vec<Option<u32>>`: the committed result of a scoped run.
- `WfcJob::domain_counts(&self) -> &[u32]`, `WfcJob::domain(&self, NodeId) -> Option<&PatternSet>`, `WfcJob::entropy(&self, NodeId) -> Option<f64>`.
- `WfcJob::activity(&self) -> WfcActivity<'_>`: `active: Option<NodeId>`, `wave: &[NodeId]`, `contradiction: Option<NodeId>`, `backtrack: &[NodeId]`, without cloning.
- Restrictions go in through the existing `initial_domains`.

Until it lands, build everything else and code against these signatures.

## Working rules

- One shared checkout: no worktree, no git command that changes anything. Edit only your artifact folder. Need a change in the engine, hub or framework: message the coordinator, or fix it if it is small and clearly broken, and say so.
- `repo` for all commands, always with `SEMIO_OFFLOAD=never`. This Mac has 16 GB: one cargo command at a time per session, only for your artifact's workspace (`wfc-rust-tests.sh` shows the call). Do not build the component and do not start a playground; the coordinator does both.
- A build failure in a file you did not touch may be another machine's change still arriving. Check its modification time and retry before you change it. Never revert someone else's file.
- Test first: a language-agnostic fixture per feature, checked by Rust and TypeScript, and validated against a third-party or independent oracle.
- Concise code, no comments inside definitions, docstrings start with an emoji, paths under 256 characters.
- Notes go to `<artifact>-production.md` in this ticket folder. Do not open, close or reopen tickets or goals.
- Use Haiku 5.5 agents for read-only exploration if that helps.

## Done, per session

The behaviour above is implemented, `cargo test` for the artifact workspace and its TypeScript tests pass, and the notes list every file touched, what was run with its result, and what is still open.
