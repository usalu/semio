# 🧭️ Second build (port 6071): what the preview contains

Base: the sources of cut `27dbb94da19c` (`/Users/ueli/.l/3f08/c/27dbb94da19c`), not the live tree, which has held the third build's lists since 16:23. Clone: `/private/tmp/claude-501/s/246139639898/scratchpad/trial6071/w`.

**FINAL for the preview: variant D** (2026-12-24 23:40), served on http://localhost:6071/. Its sources change only with the coordinator's yes. Rebuilding the clone gives a byte-identical `out/` (copy kept in `trial6071/out-D`; digest over all files `2d45957bce73c464`).

## Known limit of this preview (history, 26 December, a9ff; from code)
- **A preview drawing takes about 7,700 changes, for its whole life, and a change to many layers counts once per layer or more** (ungrouping 1,000 shapes costs 1,000 to 3,000). A warning appears at 80 %; at the limit a change is refused with a sentence, and the drawing still opens, saves and exports. A reload, a duplicate and save and open keep the count.

## On top of the cut, in order

`B/` = `.cache/after-picture/`. All TypeScript, JSON and tests; no Rust, no cargo.

| # | Change | Source | Author |
|---|---|---|---|
| 1 | A stalled archive load ends with its own error, plus its export from the app-channel package | `B/1798125920046030000-load-stall` | aa3cfb07400378c9a |
| 2 | Its words and state in the library and the browser store | `B/1798125959811624000-load-stall-ui` | aa3cfb07400378c9a |
| 3 | The document being loaded is covered | `B/1798126700660072000-cover-loads` | aa3cfb07400378c9a |
| 4 | The load gate admits nothing while loading | `B/1798126884430857000-load-admits-nothing` | aa3cfb07400378c9a |
| 5 | A choice made while opening waits (live input funnel without `naturalFileActionV1`, a third-build change) | `B/1798127268894122000-choice-after-opening` | aa3cfb07400378c9a |
| 6 | A sentence for a change a load ended or refused (not announced to the builder; found because the cover law failed without it) | `B/1798127365251200000-load-interrupted-sentence` | aa3cfb07400378c9a |
| 7 | A copy is kept before every replacing read-back | `B/1798127846752257000-keep-before-every-replace` | aa3cfb07400378c9a |
| 8 | A choice made during the start waits for the start | `B/1798128081946374000-choice-after-start` | aa3cfb07400378c9a |
| 9 | Layer rows can be dragged and dropped by their label and keep their grip handle (`Tree/🪢️views`, `🍃️item`, `🧲️drag-drop`, `Tree`); a typed colour is applied (`Interpreter/✍️input-views`) | live files | ab7333e017bc355d1 |
| 10 | F2 renames, typed letters leave fields alone, tool keys work from panel rows and buttons (`Tree`, `Window`, `WindowSearch`, `keyboard-chords`, test config) | live files | a2c402120759eb191 |
| 11 | Crossing log (measurement only) | edit list `🧾️edits/crossing-log.json` | a212240848d584012 |
| 12 | Trial build only: vite config without minification, static-site edits, missing products skipped in the distribution step | clone | a212240848d584012 |

Already in the cut: the stray-release handler, the text selection CSS, `open-while-drawing`, `unmergeable-read-back`.

## Files that differ from the cut (sha256 prefix)

- `0d11500b8b40` `trial.vite.config.ts`
- `7aea540a8ff2` `🧰️framework/📦️packages/🟦️typescript/🧾️app-channel/🟦️.ts`
- `1c6c2c2cc10b` `🧰️framework/🔨️modules/🖱️ui/🧱️elements/🌳️Tree/🍃️item/🟦️.tsx`
- `f25767b133fc` `🧰️framework/🔨️modules/🖱️ui/🧱️elements/🌳️Tree/🟦️.tsx`
- `ce475dc63e49` `🧰️framework/🔨️modules/🖱️ui/🧱️elements/🌳️Tree/🧪️tests/drag-places.test.tsx`
- `746fe50f1161` `🧰️framework/🔨️modules/🖱️ui/🧱️elements/🌳️Tree/🧪️tests/🧩️component/🟦️.tsx`
- `1903bdc54355` `🧰️framework/🔨️modules/🖱️ui/🧱️elements/🌳️Tree/🧪️tests/🪆️row-nesting.test.ts`
- `0fe26d93df7a` `🧰️framework/🔨️modules/🖱️ui/🧱️elements/🌳️Tree/🧲️drag-drop/🟦️.tsx`
- `477c68449020` `🧰️framework/🔨️modules/🖱️ui/🧱️elements/🌳️Tree/🪢️views/🟦️.tsx`
- `db77a97dfb3a` `🧰️framework/🔨️modules/🖱️ui/🧱️elements/🔍️WindowSearch/🟦️.tsx`
- `a3c5f4cf2065` `🧰️framework/🔨️modules/🖱️ui/🧱️elements/🪟️Window/🟦️.tsx`
- `f403f1ec401c` `🧰️framework/🔨️modules/🖱️ui/🧱️elements/🪟️Window/🧪️tests/🧩️component/🟦️.tsx`
- `8c62b871fe71` `🧰️framework/🔨️modules/🖱️ui/🧱️elements/🪟️Window/🧪️tests/🧫️fixtures/⌨️typed-keys/🔣️.json`
- `95df5e0a2ddc` `🧰️framework/🔨️modules/🧾️app-channel/🗃️archive-load-host/🟦️.ts`
- `e1e8ccce408c` `🧰️framework/🔨️modules/🧾️app-channel/🗃️archive-load-host/🧪️tests/🐕️stall/🟦️.ts`
- `a82af2309581` `🧰️framework/🔨️modules/🧾️app-channel/🟦️.ts`
- `ea8fe6589e21` `🧰️framework/🔨️modules/🧾️app-channel/🧳️archive-transfer/🟦️.ts`
- `0202fea27f52` `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🌐️browser-store/🟦️.ts`
- `121065c87bd0` `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/⚛️react/🧪️tests/🎚️config/🟦️.ts`
- `528cc70cab42` `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/⌨️panel-keys/🟦️.ts`
- `a03a854a8d8d` `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/⏳️document-load-gate/🔣️.json`
- `15565d42d2a9` `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/⏳️document-load-gate/🟦️.ts`
- `13c0e13ba528` `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/🧫️fixtures/⌨️panel-keys/🔣️.json`
- `cb9713948935` `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/🧭️command-funnel/🟦️.ts`
- `0567ae4a335e` `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/⏳️document-load-gate/🟦️.ts`
- `2ed1be2d15d1` `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/📤️document-transfer-tabs/🔶️scope/🟦️.tsx`
- `8bc6ab851af6` `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🔀️document-switch/🔣️.json`
- `bd9b3c29189c` `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🔀️document-switch/🟦️.ts`
- `ef25c841f209` `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🔀️document-switch/🟦️.tsx`
- `968e60e9064a` `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🔀️document-switch/🧪️tests/🚧️opening-input/🟦️.ts`
- `2a3b21433cfe` `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🔀️document-switch/🧪️tests/🫥️covered-load/🟦️.ts`
- `3f2bfd7c7520` `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🔐️identity-binding/🟦️.ts`
- `7e3dea861639` `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🔒️identity-document-ports/📎️hub-port-and-document-backbone/🟦️.ts`
- `ed7199ae9cc7` `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🖱️shell-actions/🟦️.ts`
- `77cc01ea22ea` `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🖱️shell-actions/🧭️input-funnel/🚀️program-dispatch/🟦️.ts`
- `371832fb341c` `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🖱️shell-actions/🧭️input-funnel/🟦️.ts`
- `bcc0207de36f` `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🗨️dialog-origin/🛂️admission/📄️document/🟦️.ts`
- `cb344f5c2b56` `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🧵️backbone-worker/📬️document-event-messages/🟦️.ts`
- `f98548097e5a` `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📐️Canvas2dHost/🔶️scene/🟦️.tsx`
- `120c93e83d78` `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📚️DocumentLibrary/🧪️tests/🧩️component/🩺️start-watch/🟦️.tsx`
- `050f46c021a7` `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📚️DocumentLibrary/🧬️schema/🔣️.json`
- `7fa7901a6e82` `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📚️DocumentLibrary/🧭️session/🟦️.ts`
- `684f77a6a503` `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📚️DocumentLibrary/🪝️shell/🟦️.tsx`
- `d863205a6d63` `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🔌️PluginRuntime/🚚️handle-turn-drive/🟦️.ts`
- `139e792a59e9` `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🔌️PluginRuntime/🤫️commit-order/🟦️.ts`
- `3b3f7a118e1a` `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🔌️PluginRuntime/🧩️module-loader/🟦️.ts`
- `1ee7f927add9` `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🔌️PluginRuntime/🧵️turn-dispatch/🟦️.ts`
- `253ec3038733` `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🔌️PluginRuntime/🧷️handle-contract/🟦️.ts`
- `20c5d0f104d1` `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/✍️input-views/🟦️.tsx`
- `48b948adec4d` `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🪟️window-panes/⌨️keyboard-chords/🟦️.ts`
- `4026c6b448ed` `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/📦️distribution/🟦️.ts`
- `d4308880cc75` `🧰️framework/🛍️products/💻️os/🧪️tests/🧪️edit-while-opening/🟦️.ts`

## Added for the preview after the first list (rows 13+)

All from `.cache/after-picture/` (only aa3cfb07400378c9a's own hunks, third-build edits left out), in order: `no-merge-of-the-same`, `no-input-while-opening`, `camera-report-held`, `opening-from-first-paint`, `start-sign-of-life`, `start-signs-of-the-program` (+ `identity-binding`), `quiet-before-the-first-operation`, `calm-by-the-guests-own-answer`, `net-for-every-opening`, `net-superseded-and-asked-camera`, `net-every-report-confirmed`. NOT in it: the test fault hook (`net-test-fault-switch`, `…-dropped-from-builds`) and `stalled-job-sentence`. Never set `VITE_S_OPENING_GATE` or `VITE_S_OPENING_FAULT` on a release build.

## Series on D (2026-12-24, stored drawing with 100 nudges; a pass = picture, click selects, edit stored and there after a second reload)

| Series | Runs | Passed | With one automatic reload | Failed |
|---|---|---|---|---|
| presses at 0-2 s | 30 | 30 | 0 | 0 |
| plain reloads | 20 | 20 | 0 | 0 |
| 4x CPU throttle (page thread only) | 5 | 5 | 0 | 0 |

## Checks in the clone

### Whole page (`trial6071/check.cjs`, corrected 17:50)

The earlier figures here (619 files) were wrong: package names were not followed, so Tree, Interpreter, DocumentLibrary and Window were never checked. The file list is now vite's own module list for the page (2459 modules, 1807 of them workspace TypeScript) plus what TypeScript reaches from it: **1990 files**, 26191 named imports, with the engine types of cut `27dbb94da19c`. The check fails if a listed module, a changed file or one of those elements is missing from the run, and ends with a non-zero exit code on any error.

| | Already in the cut | Brought by the changes above |
|---|---|---|
| Type errors | 209 | 0 |
| Missing named exports (all erased with the types) | 5 | 0 |
| Unresolved imports (`@semio-tech/flow-core`, stubbed in this trial) | 2 | 0 |

The official type check target was not run.

Interpreter laws, clone and untouched cut alike: 275 pass, `dial-arrow-settles-onto-a-detent` fails in both (old), bun laws 28/28.

`🔤️text-overlay` and `🪶️sqlite-snapshot` differ from the live tree only by third-build lists (`text-weight`, `format-steps`); the clone has the cut's versions.

### Changed files and their tests

| Check | Result |
|---|---|
| Edit while opening (copy before every replacement) | 10/10 |
| Stall | 3/3 |
| Load gate | 31/32; `the archive effect records its real commit before refreshing history` fails the same way in the live tree |
| Cover, choice | 5/5 and 4/4 |
| Command funnel | 17/17 |
| Tree, Window, panel keys, escape ownership, keybinding route, history key route | 164/164 |
| Drag places, row nesting, crossing log | 6/6, 8/8, 2/2 |
| `keyboard-claim` test | not run: it imports two names that neither the cut nor the live tree exports |

The vitest laws ran with a minimal configuration (the owned one needs the repo runner's policy).

## Variant E: the preview candidate (2026-12-25, 06:00)

Clone `/private/tmp/claude-501/s/246139639898/scratchpad/trial6072/w`, served on http://localhost:6072/ as a proof build (test fault switch compiled in, off unless its storage key is set; never release that build). A release build must define `import.meta.env.VITE_S_OPENING_FAULT` as `""` and leave `VITE_S_OPENING_GATE` unset. D (above) stays as the fallback on 6071.

E = D + in this order: the net judges by the camera that is there; calm never refuses, cover, panel over no cover; silent toast after the person's own switch; gate holds released, held report per instance; closed canvas (ab7333e017bc355d1, two parts); "Save the stored file" from the store alone; keep the version that opened; no automatic check-in without a hub, patience with a computing guest; panel for a load the program refuses; one keydown listener (a2c402120759eb191); start cover (after 4 s), plain opaque cover; one opening state.

| Check on E | Result |
|---|---|
| Whole page type and import check | nothing the untouched cut does not have |
| Six openings twice, closed canvas, draw-save-reload | 12/12, no close button on the only canvas, shapes kept |
| Stroke 0.1-2.85 s after each opening (72) | drawn, or covered; none lost behind an uncovered canvas |
| New document after export, 20 | 20/20 |
| Rectangle, 20 nudges, Save as file, New document, 15 | 15/15, no check-in stored |
| Forced faults on five paths | swallow: one reload, then right; changed document: panel; every opening: one reload then panel; busy guest: nothing to catch |
| Reloads with presses 20, plain 10, then 5 more | all pass |
| Keys after each opening, EN and DE | r v p b select tools; editing keys right; see open points |
| Slow start (bad drawing) EN, DE | sentence at 4 s, ways out at 20 s, all three work, a late result does not disturb |

Known and left for the third build: a drawing that holds a check-in from an earlier build does not open (guest hydration; "previous copy" recovers it; the file saved from it does not open either); after choosing an example from the navbar, focus stays on it and tool keys do nothing until the canvas is clicked (D too); Escape leaves the selection (D too); the cover lasts up to 2.1 s on a stored drawing; renderer memory 1.2-1.3 GB with a 1.9 GB peak, no build-up.

### Files of E that differ from the cut (sha256 prefix)

- `0d11500b8b40` `trial.vite.config.ts`
- `7aea540a8ff2` `🧰️framework/📦️packages/🟦️typescript/🧾️app-channel/🟦️.ts`
- `1c6c2c2cc10b` `🧰️framework/🔨️modules/🖱️ui/🧱️elements/🌳️Tree/🍃️item/🟦️.tsx`
- `f25767b133fc` `🧰️framework/🔨️modules/🖱️ui/🧱️elements/🌳️Tree/🟦️.tsx`
- `ce475dc63e49` `🧰️framework/🔨️modules/🖱️ui/🧱️elements/🌳️Tree/🧪️tests/drag-places.test.tsx`
- `746fe50f1161` `🧰️framework/🔨️modules/🖱️ui/🧱️elements/🌳️Tree/🧪️tests/🧩️component/🟦️.tsx`
- `1903bdc54355` `🧰️framework/🔨️modules/🖱️ui/🧱️elements/🌳️Tree/🧪️tests/🪆️row-nesting.test.ts`
- `0fe26d93df7a` `🧰️framework/🔨️modules/🖱️ui/🧱️elements/🌳️Tree/🧲️drag-drop/🟦️.tsx`
- `477c68449020` `🧰️framework/🔨️modules/🖱️ui/🧱️elements/🌳️Tree/🪢️views/🟦️.tsx`
- `f70347af8964` `🧰️framework/🔨️modules/🖱️ui/🧱️elements/🎨️Canvas/⚓️dock/🟦️.tsx`
- `0eea86721eaf` `🧰️framework/🔨️modules/🖱️ui/🧱️elements/🎨️Canvas/📥️mode-template-drop-and-contexts/🟦️.tsx`
- `1aa322a7ca3f` `🧰️framework/🔨️modules/🖱️ui/🧱️elements/🎨️Canvas/🟦️.tsx`
- `4e6f9f3e8f0b` `🧰️framework/🔨️modules/🖱️ui/🧱️elements/🎨️Canvas/🧪️tests/🚪️close/🟦️.tsx`
- `dbae78184cd1` `🧰️framework/🔨️modules/🖱️ui/🧱️elements/🎨️Canvas/🧭️mode-layout-state-and-sync/🟦️.tsx`
- `eff6feec8a02` `🧰️framework/🔨️modules/🖱️ui/🧱️elements/🐚️ShellScope/🟦️.tsx`
- `8bd9098bd9c4` `🧰️framework/🔨️modules/🖱️ui/🧱️elements/🐚️ShellScope/🧪️tests/🧩️component/🟦️.tsx`
- `db77a97dfb3a` `🧰️framework/🔨️modules/🖱️ui/🧱️elements/🔍️WindowSearch/🟦️.tsx`
- `809aef6ae881` `🧰️framework/🔨️modules/🖱️ui/🧱️elements/🪟️Window/🟦️.tsx`
- `f46f8859d274` `🧰️framework/🔨️modules/🖱️ui/🧱️elements/🪟️Window/🧪️tests/🧩️component/🟦️.tsx`
- `8c62b871fe71` `🧰️framework/🔨️modules/🖱️ui/🧱️elements/🪟️Window/🧪️tests/🧫️fixtures/⌨️typed-keys/🔣️.json`
- `333b2a4133a1` `🧰️framework/🔨️modules/🧾️app-channel/🗃️archive-load-host/🟦️.ts`
- `e1e8ccce408c` `🧰️framework/🔨️modules/🧾️app-channel/🗃️archive-load-host/🧪️tests/🐕️stall/🟦️.ts`
- `a82af2309581` `🧰️framework/🔨️modules/🧾️app-channel/🟦️.ts`
- `ea8fe6589e21` `🧰️framework/🔨️modules/🧾️app-channel/🧳️archive-transfer/🟦️.ts`
- `62de77e06709` `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🌐️browser-store/📚️library/🟦️.ts`
- `591e246c0839` `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🌐️browser-store/🟦️.ts`
- `2b4521d7c530` `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🌐️browser-store/🧪️tests/🟦️.ts`
- `ee56458314a1` `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🌐️browser-store/🧬️schema/🔣️.json`
- `121065c87bd0` `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/⚛️react/🧪️tests/🎚️config/🟦️.ts`
- `528cc70cab42` `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/⌨️panel-keys/🟦️.ts`
- `a03a854a8d8d` `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/⏳️document-load-gate/🔣️.json`
- `15565d42d2a9` `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/⏳️document-load-gate/🟦️.ts`
- `13c0e13ba528` `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/🧫️fixtures/⌨️panel-keys/🔣️.json`
- `cb9713948935` `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/🧭️command-funnel/🟦️.ts`
- `0567ae4a335e` `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/⏳️document-load-gate/🟦️.ts`
- `5cee48b8f77d` `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/⚡️host-effects/🟦️.ts`
- `33aa21047158` `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/📣️dropped-host-effects/🟦️.ts`
- `473bda1d78e4` `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/📤️document-transfer-tabs/🔶️scope/🟦️.tsx`
- `f3dea7764ba2` `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/📤️document-transfer-tabs/🔸️document-transfer-ref/🟦️.tsx`
- `96dabaef6bed` `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🔀️document-switch/🔣️.json`
- `98cd5853508b` `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🔀️document-switch/🟦️.ts`
- `ab1b3e67df3b` `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🔀️document-switch/🟦️.tsx`
- `968e60e9064a` `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🔀️document-switch/🧪️tests/🚧️opening-input/🟦️.ts`
- `fc012d4f65c1` `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🔀️document-switch/🧪️tests/🚪️opening-hold/🟦️.ts`
- `6662cb0462f7` `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🔀️document-switch/🧪️tests/🟦️.ts`
- `2a3b21433cfe` `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🔀️document-switch/🧪️tests/🫥️covered-load/🟦️.ts`
- `afb58fac048b` `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🔎️command-bar/🔸️command/🟦️.tsx`
- `3f2bfd7c7520` `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🔐️identity-binding/🟦️.ts`
- `05f8b7ce720b` `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🔒️identity-document-ports/📎️hub-port-and-document-backbone/🟦️.ts`
- `aee721bb2b56` `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🖱️shell-actions/🟦️.ts`
- `bbe117448926` `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🖱️shell-actions/🧪️tests/🟦️.test.ts`
- `d110a1d98fc7` `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🖱️shell-actions/🧪️tests/🧫️fixtures/🔣️.json`
- `2ce6562b0295` `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🖱️shell-actions/🧪️tests/🧫️fixtures/🪟️present/🔣️.json`
- `8e09d3aa91aa` `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🖱️shell-actions/🧭️input-funnel/🎯️dispatch-target-and-view-state/🟦️.ts`
- `77cc01ea22ea` `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🖱️shell-actions/🧭️input-funnel/🚀️program-dispatch/🟦️.ts`
- `37cfd4ac20bb` `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🖱️shell-actions/🧭️input-funnel/🟦️.ts`
- `6521c0bc2f88` `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🖼️canvas-footer/🔸️canvas/🟦️.tsx`
- `bcc0207de36f` `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🗨️dialog-origin/🛂️admission/📄️document/🟦️.ts`
- `0b567bebf30d` `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🚀️plugin-lifecycle/🧱️lifecycle-state-and-install/🟦️.ts`
- `9abd79bc1434` `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🧩️shell-core-state/🟦️.ts`
- `cb344f5c2b56` `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🧵️backbone-worker/📬️document-event-messages/🟦️.ts`
- `f98548097e5a` `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📐️Canvas2dHost/🔶️scene/🟦️.tsx`
- `77701c8731fe` `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📚️DocumentLibrary/🚪️starting-cover/🟦️.ts`
- `5745b0154da0` `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📚️DocumentLibrary/🟦️.tsx`
- `64bc0875df02` `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📚️DocumentLibrary/🧪️tests/🧩️component/🔏️no-check-in-and-slow-open/🟦️.tsx`
- `9d72ae665fdb` `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📚️DocumentLibrary/🧪️tests/🧩️component/🚪️starting-cover/🟦️.tsx`
- `974c56b43d99` `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📚️DocumentLibrary/🧪️tests/🧩️component/🩺️start-watch/🟦️.tsx`
- `4ad12725ee13` `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📚️DocumentLibrary/🧬️schema/🔣️.json`
- `41b82bef34df` `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📚️DocumentLibrary/🧭️session/🟦️.ts`
- `8e13eb7c142e` `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📚️DocumentLibrary/🪝️shell/🟦️.tsx`
- `d863205a6d63` `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🔌️PluginRuntime/🚚️handle-turn-drive/🟦️.ts`
- `139e792a59e9` `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🔌️PluginRuntime/🤫️commit-order/🟦️.ts`
- `3b3f7a118e1a` `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🔌️PluginRuntime/🧩️module-loader/🟦️.ts`
- `1ee7f927add9` `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🔌️PluginRuntime/🧵️turn-dispatch/🟦️.ts`
- `253ec3038733` `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🔌️PluginRuntime/🧷️handle-contract/🟦️.ts`
- `20c5d0f104d1` `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/✍️input-views/🟦️.tsx`
- `e7de41016300` `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/🌳️tree-walk/🟦️.ts`
- `48b948adec4d` `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🪟️window-panes/⌨️keyboard-chords/🟦️.ts`
- `4026c6b448ed` `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/📦️distribution/🟦️.ts`
- `d4308880cc75` `🧰️framework/🛍️products/💻️os/🧪️tests/🧪️edit-while-opening/🟦️.ts`

Release build of E on http://localhost:6074/ (version ecfafa5ad6523486): reloads with presses 5/5, six openings once, closed canvas, draw-save-reload, New document with a stroke at once 5/5, save as file and open again: as the proof build.

## Preview e3 (release build of E, 2026-12-26)

Folder `/private/tmp/claude-501/s/246139639898/scratchpad/release-rehearsal/preview-e3`, version `fce1c0397ce417eb`, served on http://localhost:6075/ (the only server). It survives agents and sessions, not a reboot; start it again with:

```sh
cd /Users/ueli/Documents/semio && SERVE_PORT=6075 SERVE_GZIP=1 python3 -c 'import subprocess,sys; subprocess.Popen(["nohup","node",sys.argv[1],sys.argv[2],sys.argv[3]],stdin=subprocess.DEVNULL,stdout=subprocess.DEVNULL,stderr=subprocess.DEVNULL,start_new_session=True)' "$PWD/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️26/COMPLETE-DRAW-VECTOR-EDITING-EXPERIENCE/🚢️static-site/serve.mjs" /private/tmp/claude-501/s/246139639898/scratchpad/release-rehearsal/preview-e3 /private/tmp/claude-501/s/246139639898/scratchpad/release-rehearsal/port6075
```

## Preview e4 candidate (26 December, evening): series green

Clone: `/private/tmp/claude-501/s/246139639898/scratchpad/trial6072/w` (frozen). Against cut `27dbb94da19c`: hashes, diff and file copies in `/Users/ueli/semio-draw-backup-2026-12-23/sources-preview-e4` (`hashes.txt`, `changes.diff`, `files/`, `draw-module-hashes.txt`, `bridge.js`). Proof page: port 6072 (fault switch compiled in).

On top of E: commit order for committing inputs of any origin; one opening state (held while a document is replaced); panel commands and dropped files through the one gate; cover returns focus only if nobody moved it; a retired download says so; replaced documents (imports, Import Document) are stored; loan cap of 1,000,000 fuel per reactor call (bridge of the draw module re-materialized); a step with an edit of more than 128 operations is never written (store refuses; panel; status; outbox not replayed, the last saved version opens with a sentence; Export Document refused); size sentences for too large imports and exports; "Working…" after 1 s; a dropped file is pasted without position.

Series on the final build: early.sh 20/20; fill then drag 20/20 (wait median 0.76 s, worst 0.87 s); short set 12/12 with draw-save-reload, no canvas close button; save as file, New document, reopen 3/3; imports (SVG blank and into a drawing, re-import JSON and SVG, Import Document, New document; reload at once and after 5 s) 12/12 kept; export during and after an opening 20/20; export gate and size sentences as described. Before the series on the same code but the export gate: 128, 129, 300, 1,000 shapes large step + 10 edits, reload, browser closed, other drawing and back: saved version complete, sentence until acknowledged, bench over all stored files 20/20; outbox replay with the store write held back 20/20, each stroke once.

Known limits: a preview drawing that took a step over about 100 things cannot be saved from there on; files above about 48 KB cannot be imported again (SVG and JSON exports say so); a dropped file lands at its own coordinates, not at the drop point; the drop notice for a too large file names the limit but not the size; after Ungroup of 1,000 shapes the drawing takes about 40 s; the live-tree edit lists cover this state only up to `import-kept` (storage limit, outbox rule, export gate, busy sign, drop and size changes exist in the clone and the copies only).

## Preview e5 candidate (27 December): series green

Clone: `/private/tmp/claude-501/s/246139639898/scratchpad/trial6072/w` (frozen). Against cut `27dbb94da19c`: `/Users/ueli/semio-draw-backup-2026-12-23/sources-preview-e5` (`hashes.txt`, `changes.diff`, `files/`, `draw-module-hashes.txt`, `bridge.js`). Draw module unchanged from e4.

On top of e4: what a canvas picture says about itself is read through its records (🧾️meta), which wakes the keyboard drawing cursor and the typing ahead of a new text; typed keys stay with the coming text; every picture is refused with a sentence on every way in (🖼️pictures-refused, preview only).

Series: typing after a Text-tool click EN 49/50 (one miss at 0 ms) and DE 50/50 on the build before the refusal; short set 12/12, early 10/10, fill-then-drag 10/10 on the same; after the refusal: imports 12/12 kept, early 5/5, refusal cases EN and DE.

Third build: colour vision and in-place entry line are absent from the preview core; `image-import-loan` replaces the refusal; drag of one shape among 1,000 about 390 ms.
