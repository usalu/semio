# Review 7, framework and registry contract (2026-12-22)

Reviewed `Z/integration-7/tree` below `🧰️framework` and the registry contract. Edited the stage only. No Cargo, no `tsc`.
Checks run: Bun transpile and JSON parse of the non-XLSX stage (155 files, 0 bad), `rustfmt` parse of the edited Rust law,
`rebase-stage.py` (clean at the end of the review; live keeps moving).

`E` = `…/📺️renderer/🧑‍🎨engine/🧱️elements`, `R` = `🧰️framework/🛍️products/💻️os/🔨️modules`.

## Fixed

| File:line | Wrong | Fix |
|---|---|---|
| `🧰️framework/📦️packages/🟦️typescript/🧾️app-channel/🟦️.ts:3` (newly staged) | The package barrel lists names explicitly and lacked `withHostClockV1`, imported by `invocation-frames` and the wgpu `plugin-handle`. The browser build would fail | Export line for the host-clock module |
| `E/🗣️Interpreter/🎛️control-port/🟦️.ts:46` | `documentControlContext` parameter typed `queryDraft` without `names` | Added |
| `E/🗣️Interpreter/🧮️cell-grid/🖼️view/🟦️.tsx:678` | `pickBinding` possibly undefined in the sheet jump | Guarded |
| `E/…/🗜️data-window/data-window.test.ts:33,55` | JSON tuple and `undefined` typing | Cast and `expect<unknown[]>` |
| `E/🔌️PluginRuntime/📥️invocation-frames/🟦️.ts:158` | `Fault` without `scope` (the live line has it too) | `scope: {}` |
| `E/🐚️Shell/🧪️tests/🔬️wgpu-shell-chrome-parity/🪟️window-scope-laws/🦀️.rs:235` (newly staged) | The stage turned fixture `reservedChords.yielding` from an array into an object; this Rust law still read an array and would panic | Reads the `bound` keys |
| `E/🛠️ShellHelpers/🪟️window-panes/⌨️keyboard-chords/🟦️.ts` | **Stale copy reverting live** (live 17:50) | Merged: live `chordKeyV1`/`altTypedBracketV1` plus our physical-punctuation rule |
| `E/🏛️ShellHost/⌨️window-scope/🟦️.ts`, its fixture, `…/🧪️tests/⌨️window-scope/🟦️.ts` | Stale: lacked live's yielding viewer role switch | Merged: `playground.navbar.roles.viewer` is `bound` |
| `E/🏛️ShellHost/🖱️shell-actions/🧭️input-funnel/🟦️.ts` | Stale: would drop live's markup paste route. It had no `base/` copy, so `rebase-stage.py` only printed `NOBASE` | Re-added, base and hash written; later rebased |
| `E/…/🔸️document-transfer-ref/🟦️.tsx`, `…/🔸️apply-named-layout/🟦️.ts`, `E/🗣️Interpreter/🧱️node-tree/🟦️.tsx`, `R/🔌️plugin/🪟️window/🦀️.rs` | Stale against live changes of 17:50 and 18:11 | Rebased; two import conflicts resolved |

**For the coordinator:** 17 non-XLSX files (most added with `repo land checkout`) have no `base/` copy (`NOBASE`). Their recorded hashes
matched live except `input-funnel`; `rebase-stage.py` cannot merge the others if live moves. Compare the hashes before applying.

## Type errors of `typecheck-7.out` (70)

| Group | Count | Where | Evidence |
|---|---|---|---|
| a) ours | 7 | `withHostClockV1` ×2, `control-port`, `cell-grid/view`, `data-window.test` ×2, `invocation-frames:158` | Fixed above |
| b) `🪞️agent-shell-state` | 42 | Names and shell commands | Our diff is three secret-argument lines, none reported. `🐚️shell/🤖️generated/🟦️.ts` is from 11-25 and lacks `DockTab`, `resolveConflict` types, while the hand-written reducer (05:25 today) and `🖥️shell/🧬️schema` use them. `PersistedAnchor` is not in the framework barrel, `SpawnedWorkspaceStoreV1` lives in `🗂️workspace/` and is not re-exported, `DockState` has no declaration |
| b) `completion` | 7 (`input-views` 5, `draft-query` 2) | `InputProps.completion` | Rust has it (`basic-widget-props`, 12-21 04:04); the TS projection and generated file (04:06) do not. Check only |
| b) `📝️staged-args` | 7 | `./🗂️picks/🟦️.ts` missing, the rest follows | Not in live; importer 12-22 15:48 |
| b) `✍️input-views` | 2 | `../🎨️swatches/🟦️.tsx` missing, `color` follows | Not in live; importer 17:28 |
| b) `document-transfer-ref` | 4 | `⌨️gesture-keys` missing, `args` follow | Not in live; importer 17:50 |
| b) `plugin-handle:27` | 1 | Handle lacks `capture…` members of `WgpuPluginHandle` | Live file (12-20) lacks them too; our diff is the clock stamp only |
| c) resolution | 0 | | `@semio-tech/framework`, `/app-channel`, `/shell`, `ui-react` resolve to overlay **source** through root `node_modules` links. The package `node_modules` links into live's cache hold no `@semio-tech` entry. So the check is right and there is no other tree |

**Browser build:** the `b` errors about types only are erased at build time. Missing **modules** are not: the live tree
cannot be bundled now. After the rebase these imports have no file in live or stage: `🖱️tree-menu`, `🎨️swatches`,
`⌨️gesture-keys`, `🛂️manifest/⌨️shortcuts`, `📍️surface-point`, `🛬️natural-file-drop/🧩️placement`, `📢️announce`,
`🔤️chord-key`, `🗂️picks` (others' work of 15:48 to 18:11; not invented here).

## Compile reading (Rust)

No defect found beyond the law above. Checked: every `ViewModel` literal and destructure has `host_clock`; `ArgPresentation`
has no exhaustive match to extend; `editable_table_window_row_picking`, `TablePicks`, the prepared matrix render and
`TableDataSource` are used only by XLSX (other reviewers); the repeated `native: {…}*` macro arm fits the deflate, binary and
PDF users; `ArtifactOwnedToolJobContext.view_state`, `inflate_raw_bounded` re-export, `pack_rt` in the wgpu exchange.

## Behaviour changes for other plugins (all read as intended)

| Change | Effect |
|---|---|
| ZIP decode | Refuses more than 512 MiB declared, and a member that inflates past its declared size |
| OPC | Folder records are skipped (docx, pptx, 3mf too) |
| XML | CRLF→LF, attribute whitespace→space, BOM accepted, Unicode names, nesting limit 512. CRLF no longer survives a round trip |
| CSV | A quote inside an unquoted field is literal (before: opened quoting) |
| MCP audit | `input_hash` is over the redacted input; `confirmation` and `passphrase` redacted for every capability |
| Commands | View state carries `hostClock`; recorders and agent mirrors drop secret arguments |
| Clipboard | Document view carries the UI locale; paste goes through `paste_selection_emit` (default unchanged) |
| Scene paging | Every `table` window now advertises its body in the action view, so more window requests per view |
| Panel hotkeys | Stay quiet when an app already took the key |
| Shell chords | macOS Option matches the physical key; `ui.find.toggle` goes to an owning window first (React only) |

## Not decided by reading

- wgpu has no "owned" yield: an app cannot take `mod+f` there. The law now compares `bound` controls only.
- Whether the added table bodies can exceed the view-context window limit on layouts with many tables.
- `chordKeyV1` is not in live, so how it combines with our macOS Option rule is unchecked.
- The merged window-scope, chord and paste laws are not run.
