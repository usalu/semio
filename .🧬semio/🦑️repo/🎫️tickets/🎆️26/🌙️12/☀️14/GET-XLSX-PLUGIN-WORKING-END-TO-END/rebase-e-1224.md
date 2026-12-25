# Rebase onto the live tree, 24 December evening (`xlsx-rebased`)

Result: `/Users/ueli/.l/3f08/xlsx-rebased`, a copy-on-write clone of live (from 19:00, followed until about 19:40) with `features-large` merged in three ways. Live, `features-large` and `xlsx-next` were not written. Nothing is compiled by Cargo.

## Run again

In `/Users/ueli/.l/3f08/xlsx-work/rebase-e/`:

- `python3 -I rebase.py` brings in only what `features-large` changed since the last run; resolutions stay.
- `python3 -I follow.py` brings in what live changed (untouched files are cloned again, written files merged). Do not run it while live is half-synced.
- A conflict is left unwritten, with markers in `state/hand/<key>`; `hunks.py <key>` shows it; after settling: `python3 -I rebase.py --done <path>`.
- `walk.ts <tree>` (bun), `mods.py <tree>` (Python 3.11+), `typecheck.py`, `suites.py`.
- A later run does not repeat the hand work, but a new clone (`clone.py`) would.

## Counts

Stage: 1821 files, 266 deletes. First run: 908 new, 768 ours only, 100 merged without conflict (27 of them on the 07:10 resolutions), 266 deletes applied, 43 by hand, 1 dropped (`🔀️actions/🧩️session-and-topology`: live moved its content into `📨️dispatch-app-switch`, which carries our `host_clock`). Seven more conflicts when live moved during the work.

## Decisions

Paths are under `🧰️framework/🛍️products/💻️os/🔨️modules/` unless written otherwise; "Shell" is `📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost`.

| File | Decision | Why |
|---|---|---|
| `🏪️store/👷️worker/📁️folder/✍️write`, `📁️folder/🟦️.ts` | our conditional writes through live's `folderRequest`; live's image ports and 423/507 codes; `folderDivergedFromHeld` gone | both; the precondition replaces the preflight read |
| `📁️folder/🌐️browser` (+ schema, cases, laws) | added: `if-match` / `if-none-match` writes, `DELETE` with the seen digest, a lock-free `fetch` for the page, `folderFetchV1` | our writes and "Delete from this device" need the folder route's contract; a page read must not take the writer's lock |
| Shell `🗃️browser-documents` | live, plus `onRemoved` | the list and open set must drop a document removed in the band |
| Shell `📤️document-transfer-tabs/🔶️scope` | union; live's too-large and view-only handling around our read/submit split; our saves skip an unopenable archive; delete, version and raw reads go through `folderFetchV1` | both |
| Shell `🗄️shell-uri-documents/🟠️close-document`, `🗂️local-catalog/🔁️autosave`, `🗂️local-documents` | our boot reopen and autosave; live's last document, "attach a browser folder only after an edit" and wait for transfers are inputs of it; removal forgets the last-document record | two restore mechanisms composed, not run in a browser |
| `💾️saved-state` | live's code `document-too-large` replaces our `folder-archive-too-large` | same problem |
| Shell `🍞️transient-notice`, `📬️artifact-opening/🟠️open-entries` | live's `details` / `available`; our dismissal timer kept | live says the view times itself, but that view has not arrived; drop our timer when it does |
| Shell `🚪️program-retirement/🧹️unload`, `✅️check-in-sync`, `🚪️close-guard` | our decision at leaving time; live's `silent`, and `confirmUnloadV1` respected | both |
| `🔌️PluginRuntime/🚚️handle-turn-drive` | `ingressErrorV1`: packed fault first (ours), else live's canonical JSON | both forms |
| `📬️typed-result` | our settle, then live's `announce` | both |
| kernel `🎛️activation-registry` | ours: no `fetchAssets` | both stop fetching undeclared assets |
| `🖱️ui` stylesheet, `🌗️text-contrast` law | live's `--element-ink`; our step variable removed; law recomputed for live's ink (13 of 13 pass) | same problem |
| `🌳️Tree/🍃️item` | live | wrapping replaces truncation |
| `🚧️WindowContentDeadLine` | live's four-edge overlays including our quick-action row | both |
| `🌱️value/.../🎚️record` | ours | live is the stage's base; the stage never stored it (`rebase.py` handles that) |
| `🧵️instance-root` | live's `snapshot_pack` | genesis plus history as ours, with a head seal |
| `🔀️plugin-exchange`, `reserved-jobs`, `natural-file`, media artifacts, `workbook.rs`, folder endpoint | union (endpoint: our `held`) | both |
| MenuBar, natural-file-action, load effects, picked-file JSON, event log, ShellHost, core, shell-uri, panel hosting, small import conflicts | union | both |
| `🛂️manifest/🧱️app-surface` | `#[path]` of `secret_args_tests` fixed | **same error is in `features-large`** (path leads nowhere) |
| Shell `🟦️.tsx` and `shell-uri` after 19:15 | live's newer versions **not** taken | they drop the documents dialog and guest recovery and use members core does not return |

## Laws adapted (check these)

- `🧷️folder-archive-conflict`: live's "too large" words. `🗄️folder-hub-durability`: 507 is `quota-exceeded`.
- `fault-notices` "not told, once": the second page is another operation (our law tells one operation once).
- `document-rebind` `swap.test.ts`, `🟦️.test.ts`: writes name the stored archive (7 and 5 pass).

## Checks

| Check | Result |
|---|---|
| Import and export walk (2046 files) | 20 problems, all also in live: 5 missing modules (below), wasm bindings and packages, type-only re-exports |
| `mod`, `#[path]`, include, Cargo path | only-here: see open points; the rest is missing in live too |
| Conflict markers | none |
| App channel | 27 in Rust and the three TypeScript constants |
| Stage files missing | one, the dropped file |
| Bun suites importing hand-resolved files | pass except the five below |
| Locks, type check, vitest | queued: `24-rebase-locks`, `25-rebase-typecheck`, `26-rebase-suites` |

Failing bun tests: `hub-actor` schema and WGPU `assets.test.ts` (fail in live too); `host-outcome` and `document-load-gate` (module missing); `fault-notices` "a command refused on its way in keeps the guest's fault". **Decision needed** for the last: live wants an undeclared refusal to quote the guest's cause, our laws and two fixtures want one translated sentence. Ours kept.

## Open

- Live imports modules that are on no disk here, so **a bundle of this tree fails**: `🛠️ShellHelpers/🗂️byte-file-import`, `🛠️ShellHelpers/🔗️launch-link` (and its hook), Shell `🪪️shell-session`, `🖼️IconRenderHost/📤️export/📬️delivery`.
- `📸️remodel` modules named by `#[path]` arrived in live after the last follow or not yet; not part of the XLSX build.
- In the stage itself: `🗺️sheet-view` `painter.json` and `🚦️rules` `navigate.json` are not written; `🗃️data/tools.rs` names `../🧪️tests/🔬️tools` but the test is in `🗃️data/🧪️tests`. Their authors are at work.
- Live's interrupted-runs band is in the tree but not mounted (live's own ShellHost is incomplete).
- Live's local-documents dialog and our Files dialog both exist; one should go.
- `node_modules` are real folders of links as in `xlsx-next`; package links point into the clone.
- Unverified: every Rust file, the browser behaviour (restore, undo after reload, delete in the browser folder, leave question).

## Later the same evening

- The five missing modules have arrived: the walk has 8 problems besides wasm bindings and packages, all type-only re-exports also found in live. The bundle warning under "Open" is obsolete.
- Bun suites: `host-outcome` and `document-load-gate` load now. `document-load-gate` "records its real commit" fails because its mock lacks `committedExamplesByProgramRef`, which live's own source reads (same in live).
- Scripts read `xlsx-rebased` again (a real folder); `xlsx-next` is the older tree that compiles.
- `complete.py --loop` checks every 20 minutes whether live's Rust framework and hub are complete (`complete.log`). At 20:23: 27 problems (nest and dwg-prototype members missing, among others).

## Rebased shell against a component built from `xlsx-next`

Compared by reading: app channel (codec and Rust channel identical, version 27), WIT files (identical), component calls and message tags of the shell (identical), every serialized Rust type of `framework/modules`, `spr` and `plugin`.

| Difference | Older guest | Needed in the shell |
|---|---|---|
| New optional fields `UtilityDefinition.group_label`, `AppScopes.window_catalogue`, World3d overlay `color`; new icon names; `WindowEngagementControl::CatalogueState`; effect `request-media-frames` | never sends them | nothing |
| History transition tag `Members` | never writes it | nothing |
| Shell command `shell.documentRestored` (ahead of an undone or redone document load) | does not send it: the example picker is not set back after such an undo | nothing, cosmetic |
| Action `openSharedLink` | not declared | nothing: the shell checks `actionIds` and says it is unsupported |
| Generated `manifest` types (`label`, `from`/`into`, `packageId`, `executionProtocol`, `receiving`) | the Rust in `xlsx-next` already has these fields; only its generated TypeScript was old | nothing |

No real difference, so no tolerance code was added.

## Brought to the state of `g1-m17` (about 21:50)

- `mesh.py <origin>` (after the Lowpoly tool) keeps `~/.l/3f08/mesh-live` (framework, hub, stdio); `mesh-apply.py [--apply]` merges it into `xlsx-rebased`. Start them only with `repo --language=en capacity run --memory=64 -- …`; no background loop.
- 769 files came over, 7 were too large to read (among them `hub/Cargo.lock`), same-size files were compared only for `.rs`, `.toml`, `.lock`, `.wit`. The listing split three names inside a multi-byte character; the three files were moved to their real paths.
- Applied: 337 new, 483 taken, 30 merged, 28 by hand. Live's newer behaviour replaced ours in: download limit (805,306,368 bytes), `paste_emit_into` (was our `paste_selection_emit`, renamed in the xlsx editors of this tree only, not in the stage), typed-operation stale faults (`typed-result` is theirs), the self-timed notice (our timer and duration rule are gone). Our `aria-describedby` close button, clipboard text precedence, omitted-engine chunk name and `holds` on read-back stay.
- `mods.py` fixed: `# [path]`, `pub(crate)mod` and `\u{…}` paths were false positives.
- Rust side by `mods.py` and `complete.py` (on this tree): framework, hub and stdio have no missing module, member, target or inherited dependency and `ToolRunRetargetableJob` agrees; the two missing dependencies are hub's `semio-s-artifact-nest-2d` / `-3d` under `✏️s/🔌️plugins/🪺️nest`, outside the followed folders. 19 `include!` targets are missing in these folders.
- TypeScript walk: no missing module besides wasm bindings and packages.
- Not compiled. Type check queued as `24-rebase-typecheck`, then `25-rebase-suites`.

## Merge seams of the web shell, 25 December (about 00:35)

The page stopped at `useInterruptedRunsV1 is not defined`. In `xlsx-rebased` the hand merge of `ShellHost` had dropped live lines, and several files were older than their callers.

| Where (ShellHost unless written otherwise) | Repair |
|---|---|
| `🟦️.tsx` | interrupted-run band, its bar condition, the sample offer, both imports and `\|\| browserOnly` on the folder offer back from live |
| `🗄️shell-uri-documents`, `🎮️focus-and-input`, `📤️document-transfer-tabs` | pass `rememberLocalFolder`, `syncProgramIdentity`, `activeAppTitle`, `exportDocumentArchive`, `importDocumentArchiveFile` on; `importDocumentArchiveFile` split out as in live |
| `🗃️browser-documents/🟦️.tsx`, `📋️panel-hosting/🟠️mode-windows`, `🌐️World3dHost/🔭️scene-schema`, `⏰️shell-chrome-deadline` law, repo remote-cache and remote-execution (with two imports) | live's current lines |
| manifest `🍔️menu-bar`, `🍔️MenuBar` (also in `features-large`) | menu ids of the grouped menus in the union; row icon typed as `ControlIcon` |
| `⛓️key-chain` law | expects the stage's `withGridStampV1` wrapper |

Kept ours: the browser list opens with `reconnectLocalFolder` (live: `rememberLocalFolder`, which here only records).

Type check (`logs/typecheck-rebase-e.txt`, full lines in `typecheck-rebase-e-full.txt`): 1 new error, `📬️artifact-opening/🔶️catalog` TS2741 `workflows`. Harmless at run time: `descriptorIoEntries` only uses the manifest object as a `WeakMap` key. No TS2304 or TS2552; the missing exports are type-only and also in live. Walk: 2094 files, the one finding live does not have is a `type` import (`SyntheticEvent`).

Bun laws of ShellHost and MenuBar, file by file: failing as in live are `command-bar` (command phase), `export-effects` (2), `agent-artifact-route` (hangs, run it alone with a time limit) and `hub-actor` (schema). One `bun test` over all files at once does not end, because of that hang. Vitest of ShellHost and MenuBar did not get a capacity grant; queued as `queue/80-rebase-shell-vitest.sh`. There is no jsdom boot law, so the boot itself is unverified.

Live moved again during the work (`🎮️focus-and-input` shared mode utilities, `🔸️command`); not taken.
