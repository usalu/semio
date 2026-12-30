# 🧩️ Feature tree merge, prepared 2026-12-28

Result: `~/.sbct/live-merge` (overlay: repository paths, `_MANIFEST.tsv`, `_DELETE.txt`). Live sources untouched. **Nothing compiled or tested.**

Rerun: `python3 -I converge-live-1228.py --report`; resolutions: `converge-resolve-1228.py`; files outside BIM: `converge-live-1228-framework.txt`. A changed input turns its resolution into a conflict.

Ancestor: commit `bcf017ebf0b` (fallbacks `efdf149e663`, `features1223-base`).

## Counts (BIM trees plus listed files)
| Class | Files |
| --- | --- |
| identical | 10312 |
| only in feature tree | 1770 |
| only live, new | 2 |
| live unchanged: feature | 980 |
| feature unchanged: live | 8 |
| live equals or is contained in a predecessor | 32 |
| merged cleanly | 26 |
| resolved by hand | 42 |
| deleted | 14 |
| open conflicts | 0 |

## Decisions
- Feature versions win where they supersede live: unit/locale typed entry, building placement, engagement surface, READS lists.
- Behaviour change: English `7,5` is now refused as ambiguous (live: point 7,5).
- Deleted: BIM cursor keys (host keyboard cursor replaces them), two `set-view` fixture sets, live's `locale.json` pair. Two German entry tests re-expressed.

## Framework APIs live lacks (none found renamed)
| API | Feature file (under `🧰️framework/🔨️modules` unless noted) | BIM user |
| --- | --- | --- |
| `HelpDefinition/Page/Step`, `AppDefinition.help`, builder `.help` | `🛂️manifest/📖️help/🦀️.rs` | `✏️editor/📖️help` |
| `NumberShape`, `NumberFault`, `canonical_text`, `localized_text`, `program_number`, `read_number` | `🖱️ui/🌐️locale/🔢️number/🦀️.rs` | units, field codecs |
| `TreeWindows::is_selected/revealing` | plugin `window-kits/🌳️tree` | panels, play-app |
| `with_lanes`, `scene_pages_patched` | plugin `🪟️window` | world window, gestures |
| `world3d_selection_json_painted` | `window-kits/🌍️world3d` | `🖌️render/🧊️world` |
| `DxfPiece/Styling/Symbol`, `take_pieces`, `finish_apart` | stdio `dxf/…/📐️drawing` (new crate) | underlay, DXF import |
| `PdfPageCursor/Refusal`, `Scanned` | stdio `pdf/…/📐️drawing/🌊️stream` (new crate) | underlay |
| `PlaneAngle`, `UnitKind`, `of_unit`, `si_name`, `unit_type` | stdio `ifc/📐️geometry/📏️units` | IFC units |

All are ported into the overlay, merged over live. One conflict (`🪟️window`): feature lane split with live's chunking. Triangulation is taken for behaviour.

## Compile order
1. Rerun the script; require zero `conflict`.
2. Copy the overlay over a copy of live (or live); apply `_DELETE.txt`. Before the first cargo run all of it must be present: stdio crates and workspaces; framework files; BIM tree; `📋️build-owners.json`; locks.
3. Through `repo cargo`: `metadata --locked` for model, `✏️s`, `🌎️hub`, bridge; regenerate failing locks.
4. Check `semio-hub-bim-component` (`wasm32-wasip2`).
5. Regenerate descriptor, manifest TypeScript and catalogs; decide the channel (live 28 composition kept).
6. Tests.

## Unresolved / unverified
- Compile, types, borrow and match errors: the API check compares names, field sets and arity only.
- TypeScript/React/wgpu host sides of help, tree reveal and number fields are **not** ported; BIM TS relative imports resolve.
- Cargo locks and `build-owners` were merged by script.
- Other feature-tree framework changes (seal fixes, inference cutoff, hidden line, mesh edges) are left out.
- Crate size limits not run; the 26 clean merges were not reviewed line by line.
- Live is edited concurrently.

## Compile, 2026-12-28 (superseded for applying by the section of 2026-12-29)

`~/.sbct/lchk.sh 10`, after the final converge rerun: exit 0 (`semio-hub-bim-component`, `wasm32-wasip2`, private copy `~/.sbct/live`). Nothing tested, no TypeScript checked.

The green check needs two stand-ins that exist only in the private copy (`~/.sbct/local-standins.py`), so **live plus the overlay does not compile until live's owners finish**:
- `✏️artifact-editor-trait`: the default `admit_paged_file_action` is missing while natural-file and energy use it (blocker `g1-m15-665`).
- stdio `📕️xlsx`: `set-worksheet-pane/🔣️.json` missing and `canonical-edit` has a type error; the copy uses the feature tree's xlsx folder.

### Fixed
No BIM source was edited for compile errors: every error was framework the merge had not carried.
- Converge conflicts resolved by rerunning `converge-resolve-1228.py` (rules unchanged).
- Hub `Cargo.lock` resolved; adds `semio-s-artifact-energy-model-editor-file-transfer`.
- `triangulation/⚖️turn` (module missing from the framework list).
- World3d `relist_lane`; tree reveal fields (`revealed`, `revealed_row`: tree props, fields, kernel JSON, retained tree).
- Editor/app hooks (`tool_job_unbuilt`, `mounted_action_refused`, `history_edit_label`), document extent, further open extensions.
- Inference cutoff (`InferredField::unchanged`, plan resumption).
- `#[retire_owned(laddered)]` (`~/.sbct/fix7.py`).
- TypeScript: help package and its hosts, `turn-settle` refusal, volatile folder (`~/.sbct/fix5.py`), tree wire types.

### Not carried: live has its own implementation of the same
- Number-field TS hosts (`number-field`, `NumberInput`, Stepper, Slider, input views, declarative controls).
- `Window` / `WindowSearch` typed line and `resultAbove`, with their typed-line test.
- Tree reveal TS behaviour (Interpreter `tree-windows`): not ported.

### Apply to live
`~/.sbct` is outside the repository and not durable. A plain converge run wipes the overlay, so keep the order. `preserve.py` holds snapshots of the hand-carried files; `stale.py check` lists those live has changed since (redo them with `lmerge.py`, `tsmerge.py`, `tsresolve.py`).

```sh
T="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️26/GET-BIM-PLUGIN-WORKING-END-TO-END"
cd ~/.sbct
python3 -I preserve.py save && python3 -I "$T/converge-resolve-1228.py" && python3 -I "$T/converge-live-1228.py" --report
python3 -I preserve.py restore
python3 -I stale.py check && command grep -ac '^conflict' live-merge/_MANIFEST.tsv
rsync -rlc --exclude=_MANIFEST.tsv --exclude=_DELETE.txt live-merge/ /Users/ueli/Documents/semio/
cd /Users/ueli/Documents/semio && while IFS= read -r f; do rm -f -- "$f"; done < ~/.sbct/live-merge/_DELETE.txt
```
The `grep -c` must print 0. To rebuild and check the private copy: `python3 -I "$T/live-copy-1228.py"`, `python3 -I ~/.sbct/live-ignored.py`, `python3 -I ~/.sbct/local-standins.py`, `~/.sbct/lchk.sh <n>`.

## Prepared again, 2026-12-29 (second pass)

Overlay `~/.sbct/live-merge` only. **The Rust is not compiled**: the green check of 2026-12-28 was of an older overlay, and the private copy is deleted. Converge: 0 open conflicts. Static checks: no conflict markers, `#[path]` and Cargo path dependencies resolve (12961 files), hand-carried TypeScript parses, hand-carried Rust passes `rustfmt`.

| Against live | Changed | New |
| --- | --- | --- |
| BIM | 1052 | 1756 |
| Framework | 103 | 22 |
| Other | 16 | 11 |

14 deletions.

### The four hand merges are in (`~/.sbct/hand.py`)
| Topic | What was done | Tests (vitest, scratch copy of live with the overlay) |
| --- | --- | --- |
| Stale windows after a document replacement | document generation, obsolete requests, loading bodies; forced store reload uses the new store key (`next` still uses the old one) | `replaced-document` 6 of 6 |
| Gesture refusals told once | ledger gesture record; a refused app fault of a gesture is now told (live was silent) | `gesture-refusals` 10 of 10 |
| Refusal texts, person-refusals rule | one union list for TypeScript, Rust `history.rs` and the fixture (131 + 45 codes); live's named fault sentences kept; file-too-large wording | `person-refusals` 4 of 4, `framework-notices` 6 of 6, `fault-notices` |
| Tree reveal | scroll to a selected row outside the rendered window | Interpreter suite 327 of 327 |

Also tested: canvas2d paint and `useCommitDraft` (inside the Interpreter suite). `refresh-coalescing` (1) and `natural-scope` (16) fail the same way on pure live.

### Behaviour that changes for live, for its owners to accept
- An undeclared fault with no named sentence now says the general sentence. Live showed `The operation was refused (code): message`. Four of live's `fault-notices` laws and the fixture are changed with it. To keep live's behaviour, drop `general` from the `hand.py` arguments in `rebuild.sh`.
- 24 of the 45 added codes had a grouped sentence in live's fault sentences; the specific text of the list now wins.
- `app.example.unreadable` reads as the list says (live's law updated).
- `person-refusals` fixture: `interactive-job.reserved-proof` is removed from the unknown codes, since live has a sentence for it.

### Not carried
- `WindowNotice`: its users (tile notice, terrain load status, node graph, context-loss) have live's own placement; BIM does not need it. Live was not looked at in a browser for notices covered by window rows.
- `World3dNavigationHint`, Panel content width and reserved header row: live has them already. `next`'s import of the hint resolves now.
- Table: live's own reveal of a rendered row only.
- Canvas2d repaint on `contextrestored` (next's own fix).
- The other textual conflicts between the trees, as before.

### Live's compile blockers
- `admit_paged_file_action`: still missing (trait untouched for 10 h). Fix in `_owner-fixes/` (one default method, full file, built on the merged trait).
- stdio `📕️xlsx`: **left alone, its owner is active** (package manifest changed 00:40, pane sources 22:19). Still open: `🧊️set-worksheet-pane/🔣️.json` is missing, and `🧭️canonical-edit/🦀️.rs:969` pushed a `Cow` where a `Vec` is expected (not re-compiled).

### Hub lock
The merged `🌎️hub/Cargo.lock` lacks no path package. It lacks four dependency edges, all from live's own energy and block edits: `block-3d-editor -> ui-contract-colour`, `energy-model-mut-boundary -> energy-model-native-mutations-lifecycle`, `energy-model-mut-surface -> energy-engine-geometry`, `…-native-mutations-lifecycle -> value-snapshot-projection`. Registry versions were not checked. Regenerate with cargo metadata without `--locked`: on the private copy `~/.sbct/lmeta.sh`, then copy the lock into the overlay; in live through `repo cargo`. Check the list with `bun ~/.sbct/lockcheck.mjs`.

### Order to apply
1. xlsx owner finishes. Trait owner restores the default, or take `_owner-fixes/`.
2. `~/.sbct/rebuild.sh` (must end with `0 findings` and `0`). A hand merge whose anchor no longer matches stops it with the anchor text.
3. When the release builds are done: private copy (`live-copy-1228.py`, `live-ignored.py`, `local-standins.py`), copy `_owner-fixes/` over it if used, `lmeta.sh`, `lchk.sh <n>`.
4. Apply:
   ```sh
   rsync -rlc --exclude=_MANIFEST.tsv --exclude=_DELETE.txt --exclude=_owner-fixes ~/.sbct/live-merge/ /Users/ueli/Documents/semio/
   rsync -rlc ~/.sbct/live-merge/_owner-fixes/ /Users/ueli/Documents/semio/   # only while live lacks the hook
   cd /Users/ueli/Documents/semio && while IFS= read -r f; do rm -f -- "$f"; done < ~/.sbct/live-merge/_DELETE.txt
   ```
5. Descriptor, manifest TypeScript and catalogs, channel number, Rust tests (first the framework notices and cold owner), TypeScript typecheck.
