# 📋️ Note infinite canvas — design contract and lanes

Every lane reads this file first. The contract sections change only through the coordinator (the session that owns this ticket).

## Facts
- The guest (Rust, `✏️s/🔌️plugins/🗒️note`) owns the document, history and widget semantics. The canvas host (`InkCanvasHost`, React; a wgpu twin lives in the Interpreter) paints the `ink.document` wire projection and sends gestures as `InkCanvasEvent[]` through `inkApplyEvents` (`stream` | `commit` | `abort` | one-shot).
- Only note uses `SurfaceKind::InkCanvas`, so the wire may change freely. There is no compatibility duty (greenfield).
- `block_update_mutations` silently drops every host change it has no leaf for: rotation, ink colour, text weight/align, image key, math display mode, table columns and row/column count. Each needs a leaf, and a change without one must fault, never vanish.
- `note_document_bounds` starts at 0/0, so export crops blocks at negative coordinates.
- Export draws table, math and group as an empty outline.
- The host mounts every block; nothing is culled.

## 1. Widget block
New `NoteBlockNode` variant, wire tag `kind: "widget"`:

| field | type | meaning |
|---|---|---|
| `id,name,x,y,width,height,rotation,visible,locked` | as every block | |
| `widget` | text | widget kind id, for example `note.checklist` |
| `state` | canonical JSON text | validated by the kind's JSON schema |

Collections in a state are objects keyed by stable id with an `order` number, never arrays, so that two people editing different items merge.

Leaf `edit-block-widget { id, patches: [{ pointer, value? }] }`: `pointer` is an RFC 6901 pointer into the state, `value` is canonical JSON text, an absent value removes. Inverse is the exact prior values.

An unknown widget kind keeps its state byte for byte, paints a labelled placeholder, and still moves, resizes, copies and exports.

## 2. Widget extension mechanism (guest)
Home: `🗒️note/🗿️artifacts/🗒️note/🔨️modules/🧩️widgets/`. The root holds the contract and registry; one folder per kind holds `🔣️.json` (state schema, first), `🦀️.rs`, `🧪️tests/🧫️fixtures/**` (language-agnostic: state, input, expected patches, preview, export).

```rust
pub trait NoteWidget: Sync {
    fn definition(&self) -> NoteWidgetDefinition;                         // id, en/de label + description, icon, category, keywords, default/min size, aspect rule
    fn create(&self, ctx: &mut NoteWidgetCreateContext) -> NoteBlockNode;
    fn validate(&self, block: &NoteBlockNode) -> Result<(), NoteWidgetIssue>;
    fn preview(&self, ctx: &NoteWidgetContext) -> NoteWidgetPreview;       // section 3
    fn interact(&self, ctx: &NoteWidgetContext, input: &NoteWidgetInput) -> Result<NoteWidgetOutcome, NoteWidgetIssue>; // mutations for ONE edit
    fn options(&self, ctx: &NoteWidgetContext) -> Vec<NoteWidgetOption>;   // inspection rows + floating toolbar
    fn import(&self, source: &NoteWidgetSource) -> Option<NoteWidgetImport>; // confidence + blocks + assets; highest confidence wins
    fn export(&self, ctx: &NoteWidgetContext, target: NoteWidgetExportTarget) -> NoteWidgetExport; // Drawing(Vec<DrawNode>) | Markdown | PlainText | Html
}
```
`NoteWidgetRegistry` maps kind id → `&'static dyn NoteWidget`, refuses duplicates, and is the ONLY dispatch: the catalogue, `create_block_by_kind`, icons, inspection, export and import read it. The six native kinds (text, image, table, math, stroke, group) implement the same trait over their typed variants; the scattered `match block` tables for icon, label, creation and drawing go away.

Built-in widgets: `note.sticky`, `note.shape`, `note.connector`, `note.frame`, `note.checklist`, `note.code`, `note.bookmark`, `note.file`, `note.media` (audio, video), `note.kanban`, `note.chart`, `note.poll`, `note.timer`.

Nothing in a widget reads a clock, a network or a random source: ids come from `NoteIdOwner`, time arrives in the input.

## 3. Preview wire (guest → host)
The projected block carries `preview`, a small declarative tree. The host owns text measurement and layout. Both hosts implement exactly this vocabulary, so a new widget needs no host change.

```ts
type InkPreviewColor = { token: string } | { rgba: [number, number, number, number] };
interface InkPreviewBase { key: string; region?: string; label?: string; grow?: number; width?: number; height?: number; }
type InkPreviewNode = InkPreviewBase & (
  | { type: "box"; direction: "row" | "column" | "stack"; gap?: number; padding?: number; align?: "start" | "center" | "end" | "stretch"; justify?: "start" | "center" | "end" | "between"; fill?: InkPreviewColor; stroke?: InkPreviewColor; strokeWidth?: number; radius?: number; scroll?: boolean; children: InkPreviewNode[] }
  | { type: "text"; paragraphs: InkTextParagraph[]; size: number; weight?: "normal" | "bold"; align?: "left" | "center" | "right"; color?: InkPreviewColor; mono?: boolean; lines?: number }
  | { type: "field"; value: string; placeholder?: string; multiline?: boolean; mono?: boolean; size: number }
  | { type: "check"; checked: boolean }
  | { type: "button"; text?: string; icon?: string; pressed?: boolean; disabled?: boolean }
  | { type: "image"; assetKey: string; fit: "contain" | "cover" | "fill" }
  | { type: "media"; assetKey: string; media: "audio" | "video" }
  | { type: "path"; viewBox: [number, number, number, number]; d: string; stretch?: boolean; fill?: InkPreviewColor; stroke?: InkPreviewColor; strokeWidth?: number; dash?: number[] }
  | { type: "progress"; value: number }
  | { type: "clock"; durationMs: number; accumulatedMs: number; startedAtMs?: number; size: number; align?: "left" | "center" | "right"; color?: InkPreviewColor }
  | { type: "link"; from: InkLinkEnd; to: InkLinkEnd; routing: "straight" | "elbow" | "curve"; startCap?: "arrow" | "dot"; endCap?: "arrow" | "dot"; stroke: InkPreviewColor; strokeWidth: number; dash?: number[]; text?: string });
type InkLinkEnd = { blockId: string; anchor: "auto" | "n" | "e" | "s" | "w" } | { x: number; y: number };
```
A `stack` box gives every child the same rectangle, the box minus its padding, and paints them in order, the last on top. Its natural size is the largest child in each axis plus padding; `gap`, `grow`, `align` and `justify` do not apply. A press goes to the topmost child with a `region` under the pointer; a child without a region lets it through. Text centred over a shape is a `stack` of the `path` and a `column` box with `align` and `justify` `center`.

A `clock` is a countdown the host ticks. `startedAtMs` is epoch milliseconds, the same clock as `widgetInput.atMs`. Elapsed is `accumulatedMs`, plus `max(0, now - startedAtMs)` while `startedAtMs` is set, so another user's fast clock never adds time. Remaining is `max(0, durationMs - elapsed)`, rounded UP to whole seconds and shown as `mm:ss`, or `h:mm:ss` from one hour. It repaints only when the shown second changes, only while it is near the viewport, and stops at zero. A tick never dispatches an event or touches the document. Its accessible role is `timer`, and it announces only reaching zero.

`label` is already localized by the guest. A node with a `region` is interactive and must have a `label`; the host gives it the matching ARIA role and keyboard access. A `link` is resolved by the host against the CURRENT draft bounds, so connectors follow a live drag. Text is always text: a preview never carries HTML. The host opens links only for `http`, `https` and `mailto`.

## 4. New host events (host → guest)
```ts
| { operation: "widgetInput"; blockId: string; region: string; input: { type: "press" } | { type: "toggle"; checked: boolean } | { type: "commitText"; value: string } | { type: "move"; toRegion: string; index: number }; atMs: number }
| { operation: "importContent"; x: number; y: number; items: { mime: string; name?: string; text?: string; dataUrl?: string }[] }
| { operation: "reorderBlocks"; blockIds: string[]; to: "front" | "forward" | "backward" | "back" }
| { operation: "groupBlocks"; blockIds: string[] } | { operation: "ungroupBlock"; blockId: string }
```
`updateBlock` keeps carrying rotation and every style field; the guest maps each to a leaf. A multi-block gesture is ONE edit, so undo is one step.

## 5. New leaves
Block: `edit-block-widget`, `rotate-block`, `reorder-blocks`, `group-blocks`, `ungroup-block`. Text: `change-block-text-style` (weight, align). Ink: `change-block-ink-color`. Math: `change-block-math-display`. Image: `change-block-image`. Table: `rename-table-column` (row/column insert and remove exist and must be emitted). Every leaf: schema first, inverse, diff, text and binary codec, en/de history label, language-agnostic fixture, third-party oracle where the neighbours have one.

## 6. Budgets
5,000 mixed blocks: pan and zoom at 60 fps on this Mac (p95 frame under 16.7 ms), only blocks near the viewport mounted, drag of 200 blocks at 60 fps, pencil input to paint within one frame. Measured in the running app and recorded, not assumed.

## 7. Lanes and file ownership
| lane | owns (writes) |
|---|---|
| `note-guest` | `🗒️note/**/🧬️schema`, `🔨️modules/🧩️widgets`, `✏️editor`, `👁️viewer`, mutation leaves |
| `note-host` | framework `InkCanvasHost/**`, the TS side of the ink scene contract, the fixtures both canvases share |
| `note-wgpu` | the ink canvas parts of `elements/Scenes/targets/wgpu` and of the wgpu Interpreter target |
| `note-io` | `🗒️note/**/🚪️io/**`, `🏭️generator`, `🔮️oracles`; the `export`/`import` bodies once `note-guest` has landed the trait |
| `note-verify` | ticket probes, benches, `.claude/launch.json` note entries, native test debt in `🗒️note/**/🧪️tests`; reports defects to the owning lane |

A lane that needs a change in another lane's files sends that lane a message (SendMessage) with the exact change, and continues with other work.

## 8. Shared rules
- `CLAUDE.md` at the repo root binds every lane and sub-agent. Above all: no git command that modifies the repository or the working tree, no worktrees, never edit `AGENTS.md`, no comments inside definitions, no compatibility layers.
- Other agents edit this tree. Re-read a file right before editing it. Never revert an edit you did not make.
- Builds: `sh 🔒️build-gate.sh <log name> check -p <crate> --lib` (or `test -p ...`). It joins the one cargo queue this Mac has, shared with the PDF lanes, and prints the errors and the log path. Never call cargo directly, never use `repo run <project>:check` for a compile check (it scans the whole project graph, which starves while files change), never have two builds of one lane waiting.
- Pace: the account has a weekly limit. At most ONE sub-agent per lane at a time, no re-reading of whole files or audits, short reports. Finish and prove one batch before starting the next.
- Edit much, build rarely: finish a coherent batch, then check it once.
- A test is never weakened, skipped or deleted to get green. Report what fails with its output.
- Sub-agents: Sonnet for implementation, Haiku for reading and small edits, effort medium. Two agents never write the same file.
- Findings go to `📓️<lane>.md` here, newest first: what changed, what was run with its real result, what is open. Tool output goes to `🗑️generated/`.
- UI text is English and German with no default. Dependencies: none added.
