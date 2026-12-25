# 🌐️ Static site of the wfc plugin for https://wfc.semio-tech.com (24 December, read-only analysis; nothing built or started)

Marks: **[read]** = seen in the source or on disk, **[measured]** = computed from a file on disk, **[inferred]** = concluded, not run.
Paths without prefix are in the frozen copy `~/.cache/semio-wfc/serve2`. `OS` = `🧰️framework/🛍️products/💻️os/🔨️modules`,
`LIB` = `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library`, `PT` = `LIB/🏗️build/🕸️graph/📥️inference/🎮️playground-targets/🟨️.mjs`,
`EL` = `OS/📺️renderer/🧑‍🎨engine/🧱️elements`.

## Result

A static target exists, and the page needs no server. It cannot be published as it comes out today: the component is one 345 MB file
(GitHub limit 100 MB), one build serves one editor, and a reload loses the document.

## 1. Build targets

- **Per variant [read]:** `@semio-tech/framework-os-dev:build-<variant>-react` (configurations `prototype`, `release`) and
  `…:build-<variant>-react-release`, generated from the playground catalog rows (`PT:331`, `PT:337`; names in
  `LIB/🏗️build/📸️snapshot/🎯️source/🧬️generated/🔣️.json:70-86`). The command is `OS/🧑‍💻dev/🚚️distribution/📜️script.ts:36`
  `build <variant> react <prototype|release>`, a Vite production build.
- **Per plugin [read]:** the component crate gets `build-<variant>-site` and `build` = all of its variants (`PT:57-80`), here
  `semio-hub-wfc-component:build`. So it can be limited to wfc with all five editors, but it makes **five separate sites**.
  The rows are in `🌎️hub/🧩️compositions/🀄️wfc/🧩️component/📦️packages/🦀️rust/Cargo.toml:20` and following.
- **Output [read `PT:61-64`]:** `.cache/b/p/m/vite/<mode>/<first 16 hex of sha256("os-dev:<variant>:react")>/out`
  (bitmap: `6129e5921af48fe0`). Not limited to a `dist` folder; a row may author `distDir`, wfc rows do not.
- **What a variant build pulls in [read `PT`, dependsOn of `build-release`]:** catalog session, browser support, fonts, canvas runtime
  assets, flow browser wasm, **all** distribution engines (surface, editor, node graph, puzzle) even though wfc may use few of them,
  the component, assets. The `prototype` configuration changes only the command, not the prerequisites.
- **Not this:** `OS/🧑‍💻dev/📤️distribution` and `generate-distribution`/`check-distribution` are the default (`s`) variant only
  (`…/🏗️compiler/🟦️.ts`, `renderDistributionBundle` sets `SEMIO_PLUGIN` to the default variant). `build-all-playground-cdn-sites`
  covers only rows with `distDir`. `workspace:release` publishes packages, not a site.
- **Closed output layout [read]:** every `build` applies `OS/🧑‍💻dev/🚚️distribution/📇️layout.json` (14 chunks, 69 assets;
  `…/🏗️builder/🌐️vite/🟦️.ts:64`). A wfc chunk set that differs fails with "Unowned or ambiguous distribution chunk". **[inferred]** Whether
  it does is unknown; no wfc distribution build was found on this Mac.

## 2. Does the page need a server? No

- **Hub [read]:** wfc rows declare no `hub` (only `s` does). The build bakes `VITE_S_HUB_URL = S_HUB_URL ?? ""` (`…/🌐️vite/🟦️.ts:261`);
  empty means no sign-in, no directory, no socket: "purely local-first, nothing to sign in to"
  (`EL/🏛️ShellHost/✅️check-in-sync/🔶️host-mode/🟦️.tsx:68`). Keep `S_HUB_URL` and `S_DATA_DIR` unset at build time.
  No switch is needed; absence of the variable is the local mode.
- **Dev-only endpoints [read]:** `/semio-backbone`, `/semio-blob`, `/semio-stream-mux`, `/__semio/agent-bridge`, `/_semio/dev/local-session`
  are Vite dev middlewares. The build switches the agent bridge offer off (`VITE_SEMIO_AGENT_BRIDGE_OFFER=""`), the session claim needs a
  hub, the folder and blob routes need a folder or hub binding. **[inferred]** none is called by a playground document.
- **Component loading [read]:** static files under `/🔌️plugin-modules/🀄️wfc/` and `/🧵️shard`, `/🪞️vendor`, copied by
  `productionBrowserArtifactsVitePlugin` (`…/🌐️vite/🟦️.ts:238`). URLs are absolute, so the site must be at a domain root (it will be).
- **Persistence, the gap [read + inferred]:** a playground document has no space, so no persistence binding (`EL/🏛️ShellHost/🧭️opening/🟦️.ts:45`).
  Autosave exists only with a data folder served by the dev server (`EL/🏛️ShellHost/📎️local-folders/🟦️.tsx:117`). The store worker uses
  IndexedDB for blobs and the hub outbox only; no OPFS anywhere. **Edits are lost on reload.** Preferences (language, theme) stay in
  `localStorage`. Export (download) and import (file chooser) work without a server (shared-build-store.md 6.8).
  A browser-local document binding (event log in OPFS or IndexedDB) would be a framework feature of its own; it does not block a first publication.

## 3. Headers

- `SharedArrayBuffer` is optional (a heartbeat only); without COOP/COEP the `postMessage` path is used
  (`🧰️framework/🔨️modules/🎭️actor/📮️shard-client/⚙️options/🟦️.ts:17-19`) **[read]**. No wasm threads, no atomics flags found, no CSP found.
  No isolation service worker is needed (none for headers exists; the repo's service worker is the hub module store).
- Wasm is loaded by `fetch(url).then(WebAssembly.compileStreaming)` (generated `semio_hub_wfc_component.js:5348`), so it needs
  `Content-Type: application/wasm`. **[inferred]** GitHub Pages sends that for `.wasm`.

## 4. Sizes

| Item | Size | Source |
|---|---|---|
| wfc `core.wasm`, prototype | **344.6 MB** (code 324 MB, data 18 MB, no debug or name sections) | [measured] live `.cache/b/p/m/browser/prototype/modules/🀄️wfc`, 22 December |
| the same, gzip -6 | **49.1 MB** | [measured] |
| whole wfc module folder | 334 MiB | [measured] |
| other core modules | under 2 KB | [measured] |
| fonts (`infinite`) | 8.4 MiB | [measured] |
| default-variant JS and CSS, without engine wasm | 3.3 MiB | [measured] `OS/🧑‍💻dev/📤️distribution` |
| engine wasm (surface, editor, graph, puzzle, flow) | not measured; wasm-packages of the live store 37 MiB | [measured] |
| wfc component, release | **unknown**, none built | |

- **Over 100 MB: the wfc core, and nothing else.** Release differs from prototype mainly in overflow checks, debug assertions and
  `wasm-opt`: both use `opt-level=s`, 16 codegen units, lean link for wfc (`LIB/🏗️build/🎚️mode/🦀️profile/🧬️schema/🔣️.json`,
  settings `component-lean`, `componentLinks`). **[inferred]** release lands around 180-280 MB, still far over 100 MB.
- **Release may fail outright [read + inferred]:** `wasm-opt` refuses a core over `maximumOptimizedCoreBytes` = 201,326,592
  (`OS/🔌️plugin/🌐️browser-bundle/🏗️materialization/🪶️wasm-opt/🧬️schema/🔣️.json`; `…/🟦️.ts` `pluginWasmOptArgsV1` throws).
  `SEMIO_WASM_OPT=0` skips the pass.
- Five separate sites: 5 x 345 MB = 1.7 GB, over the 1 GB site limit. One shared site is required (or five compressed copies, about 330 MB,
  which is wasteful). One site with compressed core: **[inferred]** 70-110 MB.

## 5. Routes, editors, language, examples

- The editor is **baked in at build time**: `✏️s/🧑‍💻dev/🎭️variants/🀄️wfc/🚀️entry/🟦️.ts:7-9` reads `VITE_SEMIO_PLUGIN` and passes it to
  `bootFrameworkOsDev`. The catalog rows for all five are already composed into the page (`composeSpecificOsCatalogV1`), and all five share one
  component **[read]**. `?plugin=` is a declared query name (`OS/🧑‍💻dev/🔗️boot-query/🟦️.ts:12`) that the React entry ignores.
  There is no start page that chooses an editor.
- **Example:** `?example=<id>` seeds it and the in-app picker stays; `?role=viewer|editor` also works **[read, boot-query]**.
  Ids: bitmap `flowers-24`, `rooms-16`; grid2d `terrain`, `pipes`; wfc2d `hex-ring`, `terrain-ring`, `two-room-corridor`,
  `wall-roof-facade-strip`; grid3d `blocks`, `pipes-3d`; wfc3d `tower-stack`, `two-room-corridor`, `wall-roof-facade-strip`.
- **Language:** stored preference, else browser language if supported, else a picker (`EL/🏛️ShellHost/🟦️.tsx:154-161`). No default imposed. Good as is.
- **Direct links:** `index.html` and `404.html` are both written from the one HTML
  (`🧰️framework/🔨️modules/🖱️ui/🎨️styling/🏗️builder/🌐️vite/🌐️site-html/🟦️.ts:67`). Query links work as they are. For `/grid2d/`
  with status 200, copy `index.html` into one folder per variant (asset URLs are absolute, so copies work).
- **GitHub Pages:** add `.nojekyll`; keep `CNAME` and `README.md`. **[inferred]** emoji and underscore names are served.

## 6. Memory and disk on this Mac (16 GB; free disk now 23 GiB)

- Component compile: `semio_hub_wfc` peak **3.82 GiB** (prototype; `fundamental-fixes.md:111`). Lean link, so no large LTO peak **[read]**.
- `wasm-opt -Oz` on 200+ MB: no measurement found; **[inferred]** several GiB (3-8), the largest memory risk, and slow.
- Disk: a first start of `serve2` needs 38 GiB free, later starts 28 (`shared-build-store.md` 6.3a); **15 GiB are missing now**.
  A release build adds its own component and engine lanes, **[inferred]** another 5-15 GiB. `shared-build-store.md` 6.9 lists the removal of
  lanes that frees 30-40 GiB (after the last test run).
- Reusable: live prototype component (22 December, older than the current fixes; receipt-bound to the live root, do not copy by hand),
  `~/.cache/semio/cas` (13 GB, used automatically), `serve-seed` (packages). No release component and no distribution output of wfc exists.

## 7. What has to be written

No new build system. Three general pieces, schema first, each with a language-neutral JSON fixture and a third-party check:

1. **Variant at run time (small).** A site row list in the plugin's dev contribution; the entry resolves the variant from the first path
   segment or `?plugin=` against the catalog rows and, without one, shows an accessible en/de chooser made of links. Change
   `🎭️variants/🀄️wfc/🚀️entry/🟦️.ts` through a shared helper next to `boot-query`, so every multi-editor plugin gets it. One `vite build`
   then serves all five editors. **[inferred]** nothing else reads the baked variant at run time (only the entries read `VITE_SEMIO_PLUGIN`);
   `VITE_SEMIO_APP_ID` must stay empty so that `boot.defaultAppId` follows the variant.
2. **Large core modules.** Recommended: in the materialization (`OS/🔌️plugin/🌐️browser-bundle/🏗️materialization/🌉️component-bridge-source/🟦️.ts:198`,
   where `instantiate` is called) pass a `getCoreModule` that reads `<name>.wasm.gz` through `DecompressionStream("gzip")` into a
   `Response` with `application/wasm` and `compileStreaming`, announced by a small manifest, with progress and cancel.
   No service worker, no server, 49 MB per first visit instead of 345. Alternative: split into parts under 100 MB and concatenate
   (keeps 345 MB in the git history per deployment).
3. **Target `build-site` per plugin** (beside `pluginSiteTargetsForCrate`, `PT:57`): one build, then a staging script that compresses
   what exceeds a schema-declared host limit, drops `🧾️manifest.json` and `🧾️sources.json` if the loader does not fetch them, writes
   `.nojekyll`, one `index.html` per variant, verifies per-file and total limits, and writes into a given destination while keeping
   `CNAME`, `README.md` and `.git`.

## Recommended way

Source changes go into the live tree and `tree2` (`serve-sync.sh` takes them from `tree2`); builds run from `serve2`.

1. After the test runs: free disk (`shared-build-store.md` 6.9) until 46 GiB or more are free.
2. Prove the frozen copy with the planned dev start:
   ```sh
   T=$(ls -d /Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️19/DEV-WFC-WORKING-FOR-ALL-ARTIFACT-EDITORS)
   mkdir -p "$T/🗑️generated"
   "$T/serve-frozen.sh" bitmap "$T/🗑️generated/playground-bitmap.log"
   ```
   Stop the server afterwards.
3. First static build, prototype, one variant (finds layout and prerequisite problems without `wasm-opt`):
   ```sh
   cd ~/.cache/semio-wfc/serve2
   export SEMIO_LANGUAGE=en SEMIO_OFFLOAD=never SEMIO_REPO_SELF_REINSTALL=off
   unset S_HUB_URL S_DATA_DIR REPO_ROOT SEMIO_WORKSPACE_ROOT
   repo run @semio-tech/framework-os-dev:build-bitmap-react --configuration=prototype
   OUT=.cache/b/p/m/vite/prototype/6129e5921af48fe0/out
   python3 -I -m http.server 6050 --bind 127.0.0.1 -d "$OUT"
   ```
   Open `http://127.0.0.1:6050/`, check: no failing request, solve, export, import, both languages. (The plain Python server is only a
   throwaway check; the staging script of section 7 should carry its own preview.)
4. Write the three pieces of section 7 (tests first), sync, rebuild prototype, stage into a ticket folder, check all five with
   `wfc-browser-acceptance.ts` cases against the static server.
5. Release: `repo run @semio-tech/framework-os-dev:build-bitmap-react-release` (with the run-time variant this one build is the whole site).
   If `wasm-opt` refuses or exhausts memory, repeat with `SEMIO_WASM_OPT=0`; compressed delivery still fits.
6. Stage into the site repository (new target, to be written):
   `repo run semio-hub-wfc-component:build-site -- --destination /Users/ueli/Documents/wfc.semio-tech.com`
7. The user reviews, commits and pushes; Pages "deploy from a branch" on `⛳wip`, root folder. Verify `https://wfc.semio-tech.com/`.

## Risks, heaviest first

1. **File size:** publishing is impossible without compressed or split delivery of the wfc core.
2. **Disk:** 23 GiB free against 38 needed before anything can be built from `serve2`.
3. **Never run:** `serve2` has not installed, type checked or served; no wfc distribution build is known to exist. Missing files of mixed
   dates and the closed `📇️layout.json` can fail step 3.
4. **Release build:** `wasm-opt` size bound and memory.
5. **Reload loses work** (no browser persistence). Tell the user before publishing; export is the only way to keep a document.
6. **First load:** about 49 MB download and compiling a 200-345 MB module; phones may run out of memory **[inferred]**.
7. **Git growth and Pages bandwidth:** about 50-70 MB of new binary per deployment; soft limit 100 GB a month.

## Can be tried first with little memory

- Now, without any build and under 200 MB of RAM: a throwaway page that loads the existing prototype core as `.gz` through
  `DecompressionStream` and `compileStreaming` answers the main technical question (the compile itself needs more in the browser,
  about 1 GiB **[inferred]**; run it when the tests are idle).
- Then writing piece 1 and the staging script with fixtures (no compiler involved).
- Step 3 needs the disk of step 1; after step 2 its component is already built, so mainly Vite runs.

## Documents kept in the browser (24 December; written and type checked, never run in a browser)

### What existed (read before the change)

`OS` = `🧰️framework/🛍️products/💻️os/🔨️modules`, `EL` = `OS/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost`, `W` = `OS/🏪️store/👷️worker`.

- The document and its log live in the plugin program; the page asks for the whole archive (`parent_pack` + `parent_spr`, the SPR being the event log with the undo history) after every published batch (`EL/🗄️shell-uri-documents/🔸️open-document/🟦️.ts:52`, coalesced by `FolderArchivePersistenceV1`, `EL/🗨️dialog-origin/🛂️admission/📄️document/🟦️.ts:293`). Previews of a running solve publish nothing and are not written.
- The one place a write becomes durable is the store worker's folder lane (`W/📁️folder/✍️write/🟦️.ts`, `persistFolderArchive`, `writeFolder`), which speaks HTTP to `/semio-backbone`. Only the dev server answers it (`S_DATA_DIR`).
- Autosave, restore on boot instead of the example, read-back merge, kept-document list, saved state and unload guard already existed (`EL/📎️local-folders/🟦️.tsx:88-127`, `EL/🗄️shell-uri-documents/🟠️close-document/🟦️.ts`, `EL/📋️panel-hosting/🔶️brand/🟦️.tsx`). All of it was off without `VITE_S_DATA_DIR`.
- IndexedDB held blobs and the hub outbox only; no OPFS, no Web Locks.

### What was built (TypeScript only; no Rust, no crate to check)

- `W/📁️folder/🌐️browser/`: the folder lane answered from browser storage. Schema, pure core behind ports (records, locks, channel), IndexedDB adapter. A shell with neither `VITE_S_HUB_URL` nor `VITE_S_DATA_DIR` uses the virtual data folder `/@browser`; a hub or a data folder leaves everything as it was.
- One write is one IndexedDB transaction with strict durability. Writes run one at a time, a newer archive supersedes a queued one.
- One writer per document across tabs (Web Locks). The other tab reads and follows the writer's saves; edits made there are refused (`open-elsewhere`) and reported. If the writer closes and the saved copy differs from what the second tab has, nothing is overwritten.
- Full storage keeps the last saved archive and reports `quota-exceeded`. A record of a newer format, or a database of a newer version, is neither read nor overwritten. A saved document the program cannot load stays untouched; after 15 s the band says so and offers its download.
- A first visit looks as before: the first example, no band, nothing stored. Saving starts with the first change of the document's edit log after the person touched the page (`watchFirstDocumentEditV1`); an imported or opened document is saved at once. From then on the document is restored on every visit.
- `EL/🗃️browser-documents/`: the band (en, de): save state, saved documents of this editor (open, rename, delete with confirmation, download backup), new document. `navigator.storage.persist()` is asked after the first save and when the list is opened.
- Images of a saved document are held permanently in the blob store and released when it is deleted.

### Limits

- The first-edit detection reads the edit count of the history view; an example that loads after the first click would start saving early.
- The band and the shell wiring have never run in a browser; the browser scenario is their check. The adapter was run in the built-in browser (below).
- Every write stores the whole archive, not an appended tail.
- "New document" and deleting the open document reload the page. Opening another document happens in place.
- The writer lock is per document, not per editor: two fresh tabs make two documents, and the last attached one is restored next.
- A download is the existing `.semio-archive`; "Import Document" opens it. The list is per editor, not across editors.
- The dev server without `S_DATA_DIR` now also keeps documents in the browser. A static host answers no folder route, so the scenario step `102 reload` (attaches a server folder) cannot pass there; `107 browser-reload` covers that case.
- Browsers may evict storage that is not persisted, and private windows drop it on close.

### Tests

- `W/📁️folder/🌐️browser/🧪️tests/🟦️.test.ts` with `🧫️cases.json`: append and restore, absent, crash between two writes, full storage, two tabs, newer format, names and removals replayed from events; SQLite states the same final documents.
- `EL/🗃️browser-documents/🧪️tests/🟦️.test.ts` with `🧫️states.json`: the band's state table, ranked a second time by SQLite; both languages; saving starts with the first edit.
- Run with `repo test-file`: browser folder 9, band states, leaving rule and first edit 6, witness 64, save persistence law 5 (with pacing), folder read-back 5, attached replacement 4, local folders 18, program retirement 14, document opening 11, route ledger 2, all pass.
- Browser scenario `wfc-browser-acceptance.ts`: step 107 `browser-reload` (edit, saved, reload, history and picture survive, undo and redo); step 102 `reload` accepts the folder being reattached without the offer.

## Large core delivery and release size (24 December; loader measured in a browser, no Rust build)

Code: `OS/🔌️plugin/🌐️browser-bundle/📦️distribution/🗜️packed/`.

- **Packing** `🟦️.ts`: `packStaticSite(outputRoot, { signal?, progress?, level?, partBytes?, minimumPackedBytes?, hostFileBytes?, hostSiteBytes? })
  → Promise<{ path, bytes }[]>`. Every `*.core*.wasm` of 1 MiB or more becomes gzip parts `<name>.gz.000…` of 8 MiB with SHA-256 each;
  `🧾️packed.json` (path, bytes, sha256, parts) goes to the site root; refuses files over 100 MB and sites over 1 GB; a packed folder is answered
  unchanged. The site publication (`OS/🧑‍💻dev/🌐️site/📜️script.ts`) passes it as its packing step.
- **Loader** `📥️loader/🟦️.ts`, embedded in the shard worker: reads `/🧾️packed.json` (404 or an HTML fallback, as on the dev server, means
  unpacked loading as before), verifies each part, keeps it in Cache Storage `semio-packed/<sha256>` (other versions are deleted), streams all parts
  through `DecompressionStream` into `compileStreaming`, holds a Web Lock per file, posts stage and bytes on `BroadcastChannel semio.packed-load.v1`.
  Never more than one part plus the stream in memory. Exception: a plugin that declares a guest memory grant still buffers the whole core (wfc does not).
- **Notice** `🪟️notice/🟦️.ts` (en, de, both if the page and browser name neither): stages loading, unpacking, preparing; byte counts; Cancel;
  Try again (reloads; verified parts come from the cache). Mounted by `getShardClient`.
- **Measured** (built-in browser, `python3 -m http.server` on 127.0.0.1, the prototype core of 22 December): packing 4.5 s, peak 98 MiB,
  344.6 MB → 48.8 MB in 6 parts. Load to compiled module: 0.8 to 1.1 s first visit, 0.6 s from cache (all bytes there after 0.65 to 1.0 s; V8 compiles
  functions lazily, so first use costs more). Unpacked `compileStreaming` of the raw file: 0.5 s. Renderer RSS peak 1010 MiB packed against
  978 MiB raw (start 234 to 285 MiB). Missing part and cancel give their notices; after restoring the part the load succeeds. A flipped byte and a shortened part give
  "damaged" and "incomplete", and a successful load deletes the cache of another version.
- **Slow lines:** three parts load at a time, unpacked in part order (about 32 MiB held at most). A broken or stalled (30 s) connection continues
  with `Range` at the byte it reached (a server without ranges restarts that part), with growing pauses, and gives up after 5 attempts without
  progress; verified parts stay cached, so Try again fetches only the rest. Seen in the built-in browser with a server that broke parts 2 and 5 at
  byte 3,000,000: both continued there, the other parts were fetched once.
- **Browsers** (MDN, browser-compat-data, caniuse): `DecompressionStream` gzip Safari 16.4 / Firefox 113; Cache Storage in workers 11.1 / 44;
  Web Locks and `BroadcastChannel` 15.4; module workers 15 / 114. Documentation is silent on `compileStreaming` with a constructed stream
  `Response` (not tried in Safari or Firefox). The binding limit is JSPI, which the program needs anyway: Chrome/Edge 137, Firefox 153,
  Safari and iOS 27. One function, `browserSupportV1` (by feature, loads nothing): `none` without JSPI, `DecompressionStream` or module workers;
  `unsaved` without IndexedDB or Web Locks. The start page shows either notice above the cards (cards stay readable); published editor pages and
  `getShardClient` show the `none` notice, and no download starts. A storage that exists but fails to open (seen in some private modes) is only
  reported by the editor's saving band. Safari may delete the cache after seven days without a visit; private windows do not keep it.
- **Fallback:** if streaming compilation refuses a sound stream, the parts are run through once more (from the cache where there is one, else
  downloaded again) into one buffer of the core's size for `WebAssembly.compile`. Cost: the 345 MB buffer plus the engine's own copy of it,
  about 690 MB at once against about 345 MB when streaming (computed, not measured). It is off where a guest memory grant rewrites the module
  (that path buffers anyway).
- **Tests run** (`repo test-file`): packed 9/9, `🗜️cores` 2/2, site 15/15, pending-custody worker 1/1. The site publication passes
  `packStaticSite` (`📜️script.ts`).
- Not measured: real network
  (48.8 MB is about 8 s at 50 Mbit/s), instantiation and first turn, Firefox, Safari, phones.
- The older copy-time gzip (`📦️distribution/🗜️cores`, `gzipComponentCores`, used only by the demonstrator build) still exists. Follow-up: move the
  demonstrator to `packStaticSite` and delete it (left because an unclaimed edit, `gzipLevel`, was in progress in `📦️distribution/🟦️.ts`).

### Release size (read only)

- Only two profiles exist, `prototype` and `release` (`browser` and `wasm-prototype` are gone). For wfc both are `component-lean`
  (`opt-level=s`, 16 codegen units, LTO off, `strip=symbols`, `share-generics` from `.cargo/config.toml`). Release only drops debug assertions and
  overflow checks and would run `wasm-opt -Oz`. **Smallest usable: `release`.**
- The 344.6 MB: code 324.3 MB in 871,790 functions, data 18.2 MB, element table 1.2 MB, no debug or name sections. **No strip setting is missing.**
  It is monomorphised code; the FEM attribution (`ticket 26/11/22 fem-wasm-size-2026-12-10.md`: retirement cursors 42 % of live code, drop glue,
  per-record native receivers, the same app code per viewer and editor) probably applies, not measured for wfc.
- Command: `SEMIO_OFFLOAD=never SEMIO_WASM_OPT=0 repo run semio-hub-wfc-component:component:release --language=en`.
  `SEMIO_WASM_OPT=0` is required: the core will be over the optimizer bound of 201,326,592 bytes, which fails the materialization otherwise.
  The full site is the `build-site` target (release), with the same variable.
- Expected (estimate, not built): core 300 to 340 MB, packed 43 to 48 MB. Levers not taken: thin LTO for wfc in release (`componentLinks.release.thin`
  is the opt-out list; more link memory), fewer codegen units, outlining the generic families.
- Memory: the `semio_hub_wfc` unit peaked at 3.82 GiB (prototype, same link shape; `fundamental-fixes.md`). Expect 3.5 to 4 GiB for release:
  fits with 6 GB free, swaps or waits with 2.5 GB free. `wasm-opt -Oz` on 300 MB would need several GiB more (not measured).

## Start page, editor choice and `build-site` (24 December; written, not built)

`OS/🧑‍💻dev/🌐️site` is general for any plugin playground; wfc supplies only `✏️s/🧑‍💻dev/🎭️variants/🀄️wfc/🌐️site` (declaration and six SVG
pictures), named by the new `site` field of its development contribution.

### Addresses: one path per editor (`/bitmap/`, `/grid2d/`, `/wfc2d/`, `/grid3d/`, `/wfc3d/`), not `?plugin=`
- A generated `index.html` per route answers 200 on GitHub Pages, on a direct link and after a reload; no rewrite is needed.
- Only a file per route can carry its own title, description and icon before any script runs (link previews, tabs, bookmarks).
- Asset URLs are absolute, so copies of the built page work at any depth.
- `/?plugin=<variant>` redirects to the path; `?example=`, `?role=` are unchanged. An unknown address shows the start page (`404.html`).

### How an editor is chosen
The publication writes `<script type="application/json" id="semio-site">` into each route page. `bootFrameworkOsDev` reads it and boots
that variant, restricted to the plugin the build was made for. Without it (development serve) the built variant boots, or a `?plugin=`
sibling. No entry had to change. The navbar gets a last item: start page link and a menu of the editors (`EL/🧭️SiteNavigation`).

### Start page
Static HTML, no bundle and no wasm, theme colours and appearance scripts of the shell. English and German: stored choice, else browser
language, else both side by side; a choice is written to the shell's own preference log, so the editor does not ask again.

### `build-site`
On the component crate (generated in `PT` for playground rows of one contribution, on the row whose engines and assets cover the others):
`repo run semio-hub-wfc-component:build-site -- --destination /Users/ueli/Documents/wfc.semio-tech.com [--dry-run]`
(`-c prototype` for the prototype build). It depends on the static build, hard-links its output beside it, runs `packStaticSite` on that
copy (the build output is untouched; a dry run packs too, so it takes as long), adds the start page, the route pages, `.nojekyll`, `404.html`,
checks 100 MB per file, the declared budget (300 MB) and that generated pages refer only to files of the site, then writes. `.semio-site.json`
in the destination lists what it wrote; only those are replaced or removed. `CNAME`, `README.md`, `.git` are never written. No commit, no push.
Every check runs before the first write. A file it did not write and would have to replace stops it.

Large cores: the target passes `packStaticSite` (with progress) as the packing step; its parts and `🧾️packed.json` are files of the
site, so they are listed in the manifest and a later publication removes old ones. The start page is static, loads no script bundle and
nothing of the core, and every editor link states the first download size from the packed manifest in both languages (about 49 MB).

### Tests
`OS/🧑‍💻dev/🌐️site/🧪️tests/🟦️.ts` with `🔣️.json`: 11 pass, 0 fail (`repo test-file`, 2.1 s). Third parties: ajv (schema), parse5
(references), jsdom (start page script), axe-core (accessibility, colour contrast not measured), dom-accessibility-api (link names),
node zlib (packed parts). Not covered: the React navbar item.

While the tool was refused, `🔬️test-file/🧬️schema/🔣️.json` got the property `targetLocations` that the policy already used
(blocker g1-server-1376).

### Unproven until really built
The distribution build with the closed `📇️layout.json`; the route page booting its variant in a browser; the navbar item (never rendered);
the Nx resolution of `build-site` (options, configuration passed to the dependency, `-- --destination` forwarding); the start page's look.
The download size on the start page counts the packed cores only, not the shell scripts.

### Start page seen in a browser, and building from the frozen copy
- Preview over a fake editor build: `node wfc-site-preview.ts <scratch folder>`, then `python3 -m http.server`. Seen at 1280, 768 and 375 px,
  light and dark, both languages, 200 % text, keyboard focus; direct links, reload, `404.html`, `?plugin=`. Pictures:
  `wfc-site-start-en.jpg`, `wfc-site-start-de.jpg`, `wfc-site-start-phone-de.jpg`.
- The card pictures are small solves of each editor's example tiles by a plain solver (`wfc-site-pictures.py`), not by the editors.
- Each editor entry names its `example` and its card opens `?example=<id>`. Once the editors run, export each first solution and
  overwrite the five SVG files (data only; no code or declaration changes).
- Tests (24 December, `repo test-file`): site 14 of 14, wfc variant 2 of 2. The dark line in the phone screenshot is the scroll bar
  (no horizontal overflow: scroll width equals the window width).
- An editor page shows its name, "loading", the first download size and the way back until the shell takes over.
- Contrast: text 17.3, focus 3.2 (light) and 5.4 (dark), borders about 6.
- `build-site-frozen.sh <destination> <log> [prototype|release] [--check|--preview]` runs `repo run` inside `serve2` with the same refusals
  as `serve-frozen.sh`. `--check` runs nothing (tried: command printed, 44 files of `tree2` waiting to be synced); `--preview` builds and
  writes nothing into the destination. A real build has not been run.

### Leaving the page (follow-up)

The browser asks only if something would be lost (`browserWouldLoseV1`): a save pending or failed, or a change that cannot be saved. Untouched and saved documents close, reload and navigate (start page and editor links of `SiteNavigation` are plain page loads) without a question. New document and opening another one ask in the shell first when something would be lost; deleting asks always. Without any browser storage the band says so.

### Real IndexedDB (built-in browser, adapter bundled with esbuild, `python3 -m http.server` on 127.0.0.1)

Append, reload and restore; second tab refused (423) for write and delete; follower told of the writer's save; after the writer tab closed the other took the lock by itself and wrote; deletion. A quota error gave 507 and an aborted transaction 500, both left the previous head and archive whole (both faults injected by patching `put`, the disk was not filled). A factory that refuses to open makes the list reject. No real private window was tried: a private window that has IndexedDB cannot be told apart, so the note about deleted storage says it.

Found and fixed: a synchronous error inside a write left the first store's row committed; the transaction is now aborted. A follower only took over at its next write; it now queues for the lock.

### Size and time of one save (estimate from the code, not measured with a real document)

- The archive is the current snapshot plus the edit log with diffs and inverses. Bitmap 512 x 512: input about 0.3 MB, strokes a few hundred bytes each, but every kept solution carries up to 262,144 pins in payload, diff and inverse, about 3 to 6 MB per keep; with several keeps tens of MB, the bound is 80 MB. Grid2d 128 x 128 with 200 edits: about 1 to 2 MB.
- Browser storage, measured (read, compare, write): 1 MB 3 ms, 4 MB 11 ms, 16 MB 41 ms. The component encoding the archive is not measured and is the larger part.
- A save that took `d` >= 50 ms now delays the next by `4 d`, at most 8 s (`folderSavePauseMsV1`), so saving takes at most about a fifth of the time; changes in between go into one save.

### Older suites that did not run

Saved-state (derivation, lifecycle), save-unavailable hint, spawned session, sealed chrome, creation contracts and document status fail to load: `PluginRuntime/…/dead-actor.ts` and `ShellHost/🚑️guest-recovery/` are imported but missing in the live tree (another change in progress). Folder archive owner fails 2 of 7 with sources and test this change did not touch. `unload.tsx`, `spawn-program`, folder watch and folder restore have no runner.

## First build attempt from `serve2` (24 December, 10:20 to 11:00): nothing compiled

**Stopped at** `repo run semio-hub-wfc-component:build-site`, before any compile: the repo graph service refuses with
`Case-sensitive host filesystem required for a directory partition`. `serve2` is a new root on this Mac and has no funded case-sensitive compiler
lane; the graph service has no authority to birth one (`⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/🔠️case.ts:31`,
`🍎️substrate/🌱️birth/🎟️authority.ts:19-25`; only `dependencies sync|ensure`, `cache gc`, `dev playground`, `run`, `run-many`, `test`, `cargo` and
`tools setup all` may). Next step: `repo dependencies ensure` in `serve2` once (also installs the npm packages), then the build. Not tried.

**Disk** 17.7 GiB free and falling while the test runs go on; the floor given for this work is 15. A first build writes about 13 to 15 GiB
(compiler image 6, host lanes 4, products 2.5, packages 2), so it needs about 30 GiB free.

**Other faults of the path**
- `SERVE_FROZEN_NETWORK=off` cannot be used here: the dead proxy makes the graph service fail with "Unable to connect", and `CARGO_NET_OFFLINE`
  also forbids the Rustup bootstrap ("Original offline Rustup bootstrap absent"). One run reported "cannot install while Rust is installed" (rustup-init
  beside `~/.cargo`).
- `repo cargo -- locate-project` in the new root falls back to the plain store and leaves a directory partition `.cache/b/r`, which then blocks the
  build; removed again.
- The stores are mounted images, so the seed script now copies where it cannot clone.
- `build-site-frozen.sh` got `SERVE_FROZEN_BUSY=allow`, `SERVE_FROZEN_NEED_GIB`, `SEMIO_UNIT_CACHE_REMOTE=off`, `UV_OFFLINE=1`.

**State of `serve2`** `tree2` synced, then the web side taken from live (79 files of the pieces, 193 of the import closure), then 17 files that live
itself lacked fetched from other machines (`serve2-fetched-site.txt`). The import check from the wfc entry, the site script and the Vite config is
clean. The next `serve-sync.sh` would overwrite live-taken files where `tree2` changes them.

**Live build store** `.cache/b/r` was replaced at 10:09:30, before the first run here (inode of `r/m` now 162629442, was 92649592; the lanes
`pccccd` and `pa7ef7` are gone). Not done by these runs.

## Space and read-ahead (24 December, 11:00)

**Candidates checked** (`lsof -b`, no holder on any): removed `~/.cache/semio/native-fallback/19b3da900474` (release build folder of the repo
binaries, last written 18 December, 0.7 GiB private). Kept: live `.cache/b/d` (root and `✏️s` `node_modules` link into it), `.cache/b/t` (rustup
home and tools of every build), `.cache/f/closure-content` and `~/.cache/semio/cas` (written today), `~/.cache/semio-wfc/tree` (a clone: 0.0 GiB
private; written at 07:04). Free 17.0 GiB.

**What a new root will be refused by, in the order of a start** (read; only 1 and 2 seen):
1. Compiler lane: the graph service needs a funded case-sensitive lane and may not birth it. A lane-demand command may (`repo dependencies ensure`).
2. Rustup bootstrap beside `~/.local/bin/rustc`: "cannot install while Rust is installed". `build-site-frozen.sh` now exports
   `RUSTUP_INIT_SKIP_PATH_CHECK=yes`. The pinned toolchain is already below `serve2/.cache/b/t`.
3. Lane birth admission: it commits the child image (about 16 GiB, `maximumPhysicalBytes` of the live child) against the host floor of 22.8 GiB,
   counting the account's outstanding commitments (`🍎️substrate/🌱️birth/🛠️setup.ts`, `withDarwinHostCommitmentV1`). So it needs about
   **39 GiB free**, more if the unwritten rest of the live image counts (about 47). Exact arithmetic unproven.
4. Dependency store: declares `needBytes` 27 GiB on macOS (`📦️budget/🔣️policy.json`).
5. Root length bound of the plain-store fallback: 36 characters; `serve2` has 35.

`repo dependencies ensure` was not started: it would write about 3.5 to 4.5 GiB (package cache copy 1.5, Python cache and environment about 1,
`node_modules` clones and store images the rest) and births the lane of point 3; 17 GiB free allows neither under the 16 GiB rule.

## Building from the parts, without the graph service (24 December, 12:00)

**Core command** (from the live project, live store lane, no new root):
`repo cargo --store=shared --configuration=release -- build --manifest-path <serve2>/🌎️hub/Cargo.toml -p semio-hub-wfc-component --target wasm32-wasip2 --profile release`
`repo cargo` adds `--locked` and applies the profile policy itself (component lean link); rustflags come from `.cargo/config.toml`
(`-Z threads=0 -Z share-generics=yes`, max memory 512 MiB, stack 8 MiB).

**Proven:** `metadata` resolves. **Not yet run:** any compile (disk below the 16 GiB floor, 14.4 free at 12:00).

**Needed in `serve2` to get there**
- The hub workspace did not load: a sequence test crate inherits `base64_codec`, which `🌎️hub/Cargo.toml` does not declare (live lacks it too).
  Entry added in `serve2`; the hub `members` list trimmed to the 18 wfc ones; `cargo update --workspace --offline` (5174 to 1450 packages, no new
  version).
- The live Cargo home, recreated at 10:09, lacked crates of this closure; 480 files (62 MiB) were added to it from `serve-seed` (nothing
  overwritten, nothing downloaded).

**Steps of `build-<variant>-react` release, in order** (`PT:346-349`, `🧩️driver-stages/🟦️.ts`):
1. `@semio-tech/plugin-registry:session-<variant>` (TypeScript, reads the generated catalog).
2. `framework-plugin-web:support` (shard and vendor modules), `semio-os-infinite:fonts`, `framework-canvas:stage-runtime-assets`,
   `@semio-tech/assets:build`.
3. Rust for `wasm32-unknown-unknown` with bindings: flow, and the surface, editor, node graph and puzzle engines.
4. Component: core (above), descriptor emitter (native Rust), describe, receipt, native transpile (native Rust), `wasm-opt` (skipped),
   publication into `.cache/b/p/m/browser/<mode>/modules/🀄️wfc`.
5. `OS/🧑‍💻dev/🚚️distribution/📜️script.ts build <variant> react release` (Vite).
6. `OS/🧑‍💻dev/🌐️site/📜️script.ts publish` (`packStaticSite` and the pages).
Existing for a dry run of 5 and 6 (live products store, 22 December, prototype): module folder `🀄️wfc` (core 344.6 MB), `🧵️shard`, `🪞️vendor`,
three wasm packages, sessions of bitmap and grid2d.

## Dry run of Vite, and the small crate (24 December, 12:15)

**Vite** (`site-parts.sh vite prototype <outDir>`, plain bun and vite in `serve2`, `node_modules` installed there with `bun install --frozen-lockfile`
from `serve-seed`; `next` and its patch came from npm; seed cache made writable so the `nx` patch applies). Needs `SEMIO_PLUGIN`,
`SEMIO_RENDERER`, `SEMIO_BUILD_MODE`, `SEMIO_PLUGIN_CATALOG`, `SEMIO_VITE_CACHE_DIRECTORY` and `--mode`. Peak about 700 MB. **Not finished**, so
`packStaticSite` and the publication were not reached.
1. The generated catalog of the live tree lists 3 plugins and no wfc; taken from `tree2` (75) into `serve2`.
2. Products for the run: a clone of the live products image, attached read-only, then removed. It has no flow package (stubbed for the run).
3. **The closed distribution layout does not own this build** (`OS/🧑‍💻dev/🚚️distribution/📇️layout.json`, the same file in live). Missing owners found
   one by one (`site-layout-missing-owners.txt`): the asset `MapLabelSans.ttf`, seven chunks (renderer entry, host ports, installation identity, Vite
   preload helper, playground boot, pdf worker, plugin source) and the renderer entry again as an asset, where the automatic row was refused. The
   list may not be complete. `serve2`'s layout was restored. A real fix adds these rows with their own folders (schema: one emoji per sibling); it is
   a framework contract shared by every distribution.

**Small crate:** `repo cargo … build -p semio-framework-hash --target wasm32-wasip2 --profile release` from live on `serve2`'s hub manifest: exit 0,
73 s (compile 5 s), 232 MiB written, nearly all for the lane. The way works; it says little about size per crate. The component closure has 1449
crates (1074 local, 375 registry); release rlibs without debug info at an estimated 3 to 5 MB per crate give 4 to 8 GiB plus the 345 MB core
(estimate, not measured). Browser engines come on top.

**Engines the wfc editors load** (read, not run): surface (bitmap's input window paints with `Paint2dScene`) and node graph (wfc2d, wfc3d). Flow is
only for flow graph scenes (wfc scenes declare no capabilities), editor only for text editor scenes, puzzle for puzzle boards: none of the three.
There is no switch in the bundle that leaves one out: the delivery list and the layout rows are fixed; only puzzle can be made lazy.

**Live** `🌎️hub/Cargo.toml` got the missing `base64_codec` entry. The live hub workspace still does not load: `semio-s-artifact-bim-model-gbxml-xml`,
a dependency of the bim model package, is missing (half-published).

## Web half from a core (24 December, 12:45)

**One command:** `site-parts.sh <core.wasm> <destination> [--release]` (parts `site-parts-{module,support,canvas-assets,engine,publish}.ts`).
Module folder from the core (native transpile, the module's own `describe()`, channel and descriptor admission: a core that does not fit is
refused before Vite), fresh shard worker, assets, engines, Vite, publication. It refuses under 16 GB free and removes its work folder.
**Syntax checked only: the script as a whole and the module and engine steps have never run.** Vite and the publication ran in the dry run.

**Engines to build** (the ones in the products store are prototype builds of 22 December), from `serve2`:
`repo cargo --store=shared --configuration=release -- build --manifest-path <serve2>/🧰️framework/🔨️modules/🗺️surface/🧩️component/📦️packages/🦀️rust/Cargo.toml -p semio-framework-surface-component --target wasm32-unknown-unknown --profile release`
`… --manifest-path <serve2>/🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🕸️NodeGraph/🧩️component/📦️packages/🦀️rust/Cargo.toml -p semio-os-node-graph-component …`
then `SITE_SURFACE_WASM`, `SITE_GRAPH_WASM`, `SITE_WASM_BINDGEN` (0.2.129; no binary was found on this Mac, `repo tools setup` provides it)
and `SITE_WASM_OPT` (`live/.cache/b/t/m/binaryen/130/*/bin/wasm-opt`). The core command is above; the transpiler of the store is used.

**What is downloaded** (gzip 6 of the prototype dry run; GitHub Pages does send `application/wasm` with `content-encoding: gzip`, checked on
`mozilla.github.io`; the `.gz.NNN` parts are sent as they are):
- start page: about 0.03 MB (page, five pictures, icon, font);
- an editor before it can be used: scripts and styles 3.4 MB (17.5 MB unminified prototype), bindings 0.15 MB, core 48.6 MB, plus surface
  engine 2.2 MB (pixel pictures) or graph engine 3.5 MB (free shapes, free blocks); the square and block grids load neither: **52 to 56 MB**.
  Not measured: whether the 8.8 MB typst fonts are asked for once a core runs.
The start page now states this figure, computed at publication from the files (`firstDownloadBytesV1`: parts, scripts, styles, component
files and the largest engine).

**A visitor whose editor stops** reads in their language that it stopped, that saved work is kept, and gets "Reload" and "Back to the start
page" (`wfc-site-editor-stopped.jpg`). On a static site the shell leaves out the hub indicator, presence, agent notices, the chat tab, the
extensions tab and the sync tab (kept only while a save has failed). The Settings and Command panels were not opened.

**Tests** (`repo test-file`): site 17 of 17, engine omission 3 of 3, closed layout 2 of 2. No test renders the recovery screen or the hidden
controls; both were seen or not seen in the dry run.

## Release window: one script (24 December, 12:10; checked with `metadata` and a dry run, nothing compiled)

`site-release.sh [--dry-run] [--force] [--fetch-bindgen]`: preflight, `site-sync.sh`, lock and crate check, surface, node graph, core,
`site-parts.sh … --release` into `~/.cache/semio-wfc/site-release/site`. One line per stage with time and free disk, stops at the first
error, kills the running stage below 6 GB free (`SITE_FLOOR_GB`), skips stages whose inputs are unchanged (content hash of Rust sources,
manifests, locks and included files; the site stage: web files, wasm inputs, `site-parts*`). Logs go to `🗑️generated/site-release/`,
built wasm to `~/.cache/semio-wfc/site-release/artifacts/`. Run it when no other cargo run is active (`SITE_BUSY=allow` overrides).
Syntax checked, dry run passed; the watcher was tried with `sleep` (exit 75 at the floor, no child left). No build stage has run.

### Source state (`site-sync.sh [--dry-run] [--web <path>]`)

- From `tree2` by content: all wfc plugin files, all `*.rs`, `*.toml`, `*.wit`; a `Cargo.lock` only if `tree2` changed it since last taken;
  other files only if `tree2` changed them. Held: `🌎️hub/Cargo.toml` and `Cargo.lock` (trimmed) and wfc3d's scene file.
- From live: the site's web folders (wfc variant, `🌐️site`, `⚙️engine`, `🗜️packed`, `📁️folder`, `🗃️browser-documents`). Live differs from
  `serve2` in about 220 other web files; they are others' newer work and are not taken.
- Dry run at 12:02: 57 wfc Rust files from `tree2` and 2 site files from live to copy. No Rust file outside wfc differs.
- The hub lock of `serve2` holds no package that `tree2`'s lacks; the hub manifest differs by the trimmed members and `base64_codec`.
- Two stale locks were repaired in `serve2` with `update --workspace --offline` (no version changed): `🧰️framework/Cargo.lock` (one edge,
  surface workspace) and `Cargo.lock` (two edges, node graph). Without this both engine builds would have stopped at once.

### The three commands

From the live folder, `repo cargo --store=shared --configuration=release -- build --offline --manifest-path M -p P --target T --profile release`:

| | M (in `serve2`) | P | T | profile applied by `repo cargo` |
|---|---|---|---|---|
| surface | `…/🗺️surface/🧩️component/📦️packages/🦀️rust/Cargo.toml` (workspace `🧰️framework`) | `semio-framework-surface-component` | `wasm32-unknown-unknown` | `release-wasm`: s, 16 units, thin LTO, strip |
| graph | `…/🕸️NodeGraph/🧩️component/📦️packages/🦀️rust/Cargo.toml` (root workspace) | `semio-os-node-graph-component` | `wasm32-unknown-unknown` | the same |
| core | `🌎️hub/Cargo.toml` | `semio-hub-wfc-component` | `wasm32-wasip2` | `component-lean`: s, 16 units, LTO off, strip |

- `metadata --locked --offline --filter-platform T` passes for all three; no registry crate is missing in the live Cargo home; no cargo
  download is needed. Closures: core 1165 packages (1043 local), graph 661, surface 358. No features. `wasm-bindgen` 0.2.129.
- Flags come from the live `.cargo/config.toml` (the working folder), equal to `serve2`'s: wasip2 `-Z threads=0 -Z share-generics=yes`,
  max memory 512 MiB, stack 8 MiB; unknown-unknown `-Z threads=0 --cfg getrandom_backend="wasm_js"`, stack 16 MiB. No `-Z build-std`.
- The core equals `component:release` in profile. **The engines differ from their own targets:** `buildRepositoryWasmWebV1` with producer
  `browser-canvas` links them lean (LTO off); plain `repo cargo` uses thin LTO, and its policy wins over a `--config` of the caller. Same
  behaviour expected, more link memory on a small closure.
- `-p` is required: without it the core would not be linked lean.

### After the compile

| Input | Step | Output | In `site-parts.sh` |
|---|---|---|---|
| engine wasm | `wasm-bindgen --target web --typescript`, `wasm-opt -Oz` (binaryen 130) | engine package of the release products | yes |
| core wasm | native transpile, host shim, `describe()` asked from the component in node (JSPI), channel and descriptor admission, bridge, receipt | module folder `🀄️wfc` | yes |
| sources | shard worker, preview2 shim, canvas assets, Vite release, packing and publication | site folder | yes |

Not in it: fonts and the bitmap session (copied from the prototype products), `wasm-opt` on the core (skipped, over the bound).
Neither the Rust descriptor emitter nor a Rust `describe` is needed: the descriptor is what the component answers. The only host binary is
`semio-native-transpile`, taken from the live products store (20 December). If it is gone or refuses the core, build it with
`repo cargo --store=shared --configuration=release -- build --manifest-path <serve2>/🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization/🦀️native-transpile/Cargo.toml --bin semio-native-transpile --release`
(not checked) and set `SITE_TRANSPILER`.

### `wasm-bindgen` 0.2.129

The project's way is `repo run workspace:deps-wasm` (`cargo install wasm-bindgen-cli --version 0.2.129 --locked`), which compiles for a
long time and needs the graph service. A receipt says it was in the live Cargo home; that home was recreated at 10:09 and no binary is on
this Mac or in `serve2/.cache/b/t`. `site-release.sh --fetch-bindgen` takes the official release instead (7.9 MB, checksum verified, into
`~/.cache/semio-wfc/tools/`). **Not downloaded: it needs the user's yes.** `wasm-opt` 130 is present.

### Estimates

| Stage | New disk | Time | Basis |
|---|---|---|---|
| sync, locks, hashes | < 0.1 GB | 2 min | measured in the dry run |
| surface | 0.7-1.5 GB | 2-6 min | 358 packages, test rlibs about 1.7 MB each |
| graph | 1-2 GB more | 3-10 min | 661 packages, partly shared |
| core | 5-9 GB, plus 0.35 GB module | 20-45 min | the test lanes held 8.7 GB of rlibs and rmetas for 1060 of its crates at opt-level 0 |
| site | 1.5-2 GB | 3-10 min | three copies of a 345 MB core, packed 49 MB, Vite about 700 MB of memory |

Times are rough; nothing of this size has been built this way. **Peak: about 13 GB written; with the floor of 6 GB start with 22 GB free
or more** (41 GB were free at 12:10). The script asks before each stage for floor plus 3, 3, 10 and 2 GB.
Removable between stages: after both engines, the `wasm32-unknown-unknown` folders of the run's own lane; after the core, its
`wasm32-wasip2` folders (the script does both only when the next stage would be short; the unit cache may still hold the same blocks).
Before the window: finished test lanes `.cache/b/r/m/u/l/*/debug/build`, `~/.cache/semio-wfc/tree` (2.3 GB), after success `serve-seed` (4 GB).

### What can still fail

1. Compile errors on the wasm targets: tests in `tree2` are native; nothing was compiled for wasm from `serve2` with these sources.
2. The module and engine steps of `site-parts.sh` have never run; Vite in release mode against the closed layout neither.
3. Memory: the core's link peaked at 3.8 GiB (prototype); the capacity gate may make it wait.
4. The live build or products store is replaced again (as at 10:09): the script then reports missing crates or no transpiler.

### Building ahead beside the test runs (`--prepare`)

`SITE_BUSY=allow SITE_FLOOR_GB=20 SITE_JOBS=3 site-release.sh --prepare` syncs, checks the locks, builds both engines and then the core's
dependencies that no wfc crate is below, and stops before the core. These are 962 of its 1043 local crates, named by 6 `-p` roots
(`site-stable-crates.py`), with the core's profile (`component-lean`). It needs no `wasm-bindgen`. The later full run reuses the lane.
`wasm-bindgen`: `wasm-bindgen-cli` is not on this Mac as crates either, so `cargo install` would download too; neither way was taken without
the user's own yes.

### First compiles (24 December, 12:14-13:20, beside the test runs)

- **Surface engine built** (release, 5 MB, `~/.cache/semio-wfc/site-release/artifacts/surface.wasm`); **node graph `check` passed**; its release
  build, the core `check` and the dependencies have not run: free disk reached the 20 GB floor (the test lane `pacfb0` holds 19 GB; the
  lane of these builds, `p256c2`, 1.5 GB).
- First surface build failed after 337 units: `tree2`'s `🗺️tiled-map` was half-published (camera module newer than the functions it calls).
  `serve2` now holds the live folder and the three test fixtures it includes (`site-sync.sh` keeps them; `tree2` untouched).
  `site-outside-refs.py` found no other outside need; `check` and release build then passed.
- `--prepare` now runs `cargo check --keep-going` before each engine build and for the whole core. Run again when 25 GB or more are free.
- Beside tests the capacity gate gave 1 of 3 jobs: surface about 30 minutes, graph check about 20. Alone this should be far shorter.

### Core `check` for `wasm32-wasip2` (24 December, 13:21-14:06, unfinished)

Today's wfc sources were taken from live (`site-sync.sh --wfc-live`, 54 files, wfc3d's scene file excluded); `metadata --locked` passes.
`cargo check --keep-going` of the core got through 831 crates with **no error**, among them the six wfc engine crates and no artifact crate, and stopped at the 15 GB floor
(test lane `pacfb0` 24 GB). The lane keeps the result, so a rerun continues. A `site-release.sh` run without `--wfc-live` syncs wfc from
`tree2` again: before the core is linked, `tree2` must hold the same wfc sources as live.

### Disk: the serving copy's git objects (24 December, about 16:20)

`serve2/.git` was a real directory of our copy (no link, no hard link, no alternates; its 274 refs and reflog entries all exist in the live
repository). `site-release.sh`, `site-sync.sh`, `site-parts.sh` and repo's root detection (`package.json` name) do not need git objects.
The contents of `serve2/.git/objects` were deleted (HEAD, config, refs and index kept, so `git ls-files` still works): free space 18.3 to
24.6 GB, although `du` showed 23 GB (the rest were APFS clones of live blocks). `serve-seed` stays: it is the fallback for crates if the
live Cargo home is replaced again.

### State before the link (24 December, 17:10)

- Both engines built (`site-release/artifacts/surface.wasm` 6 MB, `graph.wasm` 8 MB). The core `check` for wasm32-wasip2 passed, all five
  editors and the hub component, with the live wfc sources of 17:05.
- Core for p2: `♾️infinite` mounts `world` only where its manifest declares the world crates (fixed live); `site-p2-deps.py <metadata.json>`
  finds further cases of that kind (none).
- Open: the core's release dependencies (`--prepare` builds them once 26 GB are free with floor 18), the core link (`site-release.sh`, floor 6),
  `wasm-bindgen` (user's yes, `--fetch-bindgen`). The wfc plugin always comes from live (`site-sync.sh`).
- `--prepare` starts the core dependencies from floor + 3 GB; the watcher ends them at the floor and the lane keeps the finished units.
- `--stage=core-dependencies` builds only those; an engine is skipped while the sources listed in cargo's dep-info are unchanged (`site-engine-stale.py`, records in `site-release/stamps/*.sources`).

## First link and trial site (24 December, 22:13-22:40)

- **Linked** 22:13:40 in lane `p256c2` (only `serve2` and relative-only units). Link unit 274 s, peak 3.8 GB resident. Sources:
  `site-release-core-sources.sha256` (12017 files, digest `fa6506788ef37c53...`, wfc 1865 files, `52296727ec5500ba...`).
- **Core:** 340.8 MB: code 318.3 MB (841270 functions), data 20.5 MB, elements 1.1, functions 0.9, custom sections 18 KB (`component-name`,
  `producers`). No `name` section: nothing to strip. Identical function bodies 14.9 MB (`wasm-opt` refuses a core over 201 MB).
- **Packed:** 50.0 MB in 6 parts of 8.4 MB. Site 217 files, 111 MB, largest 20.8 MB (prototype graph engine). The start page loads no script and
  no core; an editor's first opening is stated as 57 MB (9 s at 50 Mbit/s, 5 s at 100, without compile time).
- **Checks:** the component describes all five editors and five viewers, app channel 27, imports only WASI and the host shim; `site-parts.sh`
  admitted it. A wrong core being refused was not tried. The page was not opened in a browser.
- **Size by crate (proxy only):** code in the lane's rlibs 660 MB, of it wfc 232, framework 165, stdio 262 (pdf 48, dwg 36, semio 35, binary 20,
  txt 16); the linker keeps about half, so linked shares are unknown. 20 `*-tests` crates hold 29 MB and are normal dependencies
  (`wfc-2d > stdio-txt > stdio-txt-tests`, 15 MB). PDF, DWG and DXF come in through wfc2d's drawing export.
- **Web side changed for Vite:** `⏯️tool-run` TypeScript (module and SDK entry) taken from live (the shell imports `TOOL_RUN_START_ACTION_ID`).
  `site-parts.sh`: support before the module step, `--experimental-transform-types`, receipt toolchain from `rustc -vV`.
- **Missing for a publishable release:** `wasm-bindgen` 0.2.129 (user's yes), then the two engines from `site-release/artifacts`
  (`SITE_SURFACE_WASM`, `SITE_GRAPH_WASM`, `SITE_WASM_BINDGEN`, `SITE_WASM_OPT`); a browser check.

## Preparation for the second link (24 December, read only)

1. **`*-tests` crates:** they are product code under a misleading name (component splits that hold apps, io and schema parts, re-exported by the
   artifact crate, e.g. `pub use semio_s_artifact_stdio_txt_tests::TxtApps`). The real test crates (stdio pdf) are dev-dependencies already.
   `wfc-2d-tests` and `wfc-bitmap-tests` are all `cfg(test)` (0 MB). No manifest was changed; core size unchanged.
2. **Identical bodies (14.9 MB):** recommendation: one `wasm-opt --duplicate-function-elimination` pass on the transpiled core modules (no
   relink; needs the 201 MB bound of the materialization policy raised for that single pass; memory not measured; gain about 2 MB packed,
   since far-apart copies hardly compress). Fat LTO with one codegen unit would gain more but will not link 318 MB of code in 16 GB (estimate);
   thin LTO and `merge-functions` do not fold across codegen units.
3. **Export paths:** wfc2d calls `encode_drawing_reporting` (SVG, PNG, DXF, DWG) and `encode_drawing_pdf_reporting`. DWG comes with the writer
   it needs. PDF comes through `pdf-conformance-support`, which pulls the PDF mutation family; bitmap's image export also depends on the whole
   PDF artifact. A writer-only split of both paths might save 10-20 MB of linked code (rough estimate).

## Trial site with a type-consistent web half (24 December, 23:00)

`serve2` was half-taken (ShellHost used `layoutCarryRef` that its core state did not have). About 310 web files were taken from live
(backup of the replaced ones: scratch `serve2-web-before.tar.gz`); `tsc -p serve2/tsconfig.wfc-site.json` now equals live's result apart
from React type-version noise. Kept from `serve2`: `🌐️World3dHost` (live lacked `🧱️merged-chunks` and `🎚️render-quality/🟦️.ts`), with
live's `🫙️byte-file-source`. Stand-in in `serve2` only: `🟠️mode-windows/♻️descriptor-cache/🟦️.ts` (missing in live).
Site rebuilt with the same core and the prototype engines, all five editors run in the built-in browser:

| Editor | Example visible | Solve | Console | Not right |
|---|---|---|---|---|
| bitmap `flowers-24` | yes | runs, 768/768, result shown | clean | input window draws no one-pixel stems or single petals; the output showed the old picture until a panel was opened and closed |
| grid2d `pipes` | yes | yes, preview solved | clean | the grid window keeps the candidate counts |
| wfc2d `terrain-ring` | preview yes, **graph window empty** | yes | `tool-notification.window-unresolved` | graph beige with dashes, black after Solve (prototype graph engine) |
| grid3d `blocks` | yes, after more than 20 s | yes | same error | tiles look almost white |
| wfc3d `tower-stack` | preview yes, **graph window empty** | yes ("Finished · Collapsed 4, Pinned 1, Slots 5") | same error | the tower lies on its side |

`window-unresolved` is the shell's: a tool the program switches after an action from the menu bar (Fill) is not reported back to it
(`⚡️host-effects/🎛️view-state-effects/🟦️.ts:43`); it does not stop anything.

## Shell faults from the acceptance runs (shared by the five editors)

1. **Command forms show present values** (built, Rust not compiled). A mutation input declares `"x-semio-ui": { "valueSource": { "snapshot": "/output/width", "argument"?: "name" } }`; `{argument}` in the pointer picks the array record with that id. The parsers (TS and Rust) admit and check it, the manifest schema describes it, the guest's description lists it per mutation as `valueSources` (no contract type changes), and the shell (`ShellHost/📸️present-values`) reads the snapshot once when the form opens and seeds it. Typed values win; later document changes do not touch an open form; an unresolved pointer leaves the declared default, and `wfc/🧪️tests/🧫️value-sources` fails for one. Annotated: 24 wfc mutation schemas (resize, model, seed, solver, weight, cell size, periodicity). Until the values are there Execute is disabled and busy and the form says why; after 3 s without an answer it says so and offers the declared values by a button. A lone, automatically shown form is treated like an opened one. Not covered: cell sizes per axis (`change-cell-sizes`), whose present value depends on the axis chosen in the form and is a whole list; its form shows no sizes until typed. Needs the second link: without the description's `valueSources` the form behaves as before.
2. **Picker after reload.** The boot branch that restores a kept document set the empty name. `ShellHost/🖼️shown-example` now persists the shown name local-only per plugin and app and reads it back.
3. **`tool-notification.window-unresolved`.** After a menu-bar action the session view named no window; the window commands address, else the program's first one, is used (`toolNotificationWindowV1`).
4. **German.** Command categories that are no menu now have en/de names (`COMMAND_CATEGORY_LABELS_V1`). OS history rows were recorded with the text of the language shown before the change; they are now recorded in both languages. "Abschließen": the tool run toolbar row now wraps (Rust, `🪧️panel-groups`, not compiled).
5. **Form closed during a run.** Not the run: any press outside the command panel folded it. It now stays while a form is open (`Panel holdsInput`); Escape and the tab still fold it. The staged values were never lost.
6. **Trace rows "Collapsed".** The guest sends no detail: a trace record carries only key, reason and verdict, and the panel formats the reason template with no arguments. The bitmap's final row already reads "Collapsed: n pixels decided" in source. Rows in the old core: "Collapsed" only.
7. **Start time** (bitmap, this Mac, idle, local server): cold 5.5 s to the windows (packed core fetched, unpacked and compiled by 1.5 s; the rest is instantiation, catalogue and first document), warm 4.0 s (core ready at 1.1 s). The 15 to 20 s were measured under load. Parts are kept in Cache Storage and verified; the compiled module is not cached by the browser, because it is compiled from an unpacked stream, not from a cacheable network response, and the guest memory cap rewrites the bytes. A progress notice with stage and bytes exists in en/de. Nothing cheap to change.

## Graph window of wfc2d and wfc3d

Reproduced on a copy of the trial site (port 8789, old graph engine).

- **Cause of "recursive use of an object" (engine, also in the release build's sources):** `🕸️NodeGraph/🦀️.rs` decoded the node statuses into an `OrderedMap` and dropped it without retiring it; its `Drop` panics. The first scene with a run status trapped in `syncFromScenePack`, the borrow stayed locked, and every later call failed. After one panic the drop no longer asserts (`std::thread::panicking()` stays true), so only the first scene shows it. Fixed with `retire_cold()` there and in the wgpu twin. **`graph.wasm` must be rebuilt.**
- **wfc3d window empty:** the window body column did not grow, so the graph surface had height 0 (`🕸️graph/🦀️.rs`, `.grow(true)`; second link).
- **wfc2d window looks empty:** it draws, but the fitted zoom is 0.30, the minimap level of detail, and the 40 x 14 nodes are dashes. The editor's node positions are far apart for its node size; not changed.
- **Web half:** a new scene no longer re-attaches the canvas (`onSessionReady` and the session factory keep their identity).
- The old engine keeps a light canvas in dark mode; check with the new engine.

## Arrow keys in a focused 3D view

The view took plain and Shift arrows before the shell saw them. It now leaves every chord the editor binds (person's overrides applied) to the editor (`World3dHost/⌨️keyboard`, `editorBindsKeyV1`). The 2D canvas takes arrows only when the editor declares a keyboard cursor, so it needed no change. Palette command chords are not consulted, only the app's keybindings.

## Run headline and refused imports

- A run that ended is headed "Finished · <the job's last reason>" in the danger tone where that reason's verdict is danger, else "Finished · partly solved (n of m)" where decided is short of total, else as before (`tool_run_end_headline`, TS twin `toolRunEndHeadline`, shared fixture `🏁️end-headline.json`; panel `🪧️panel-groups`, Rust not compiled). The five fill jobs now give contradiction reasons the verdict danger.
- Import: the shell shows a thrown refusal or error as a notice, opens a new picker per request and keeps no chooser state (tests `📚️natural-file-action/🧪️tests`). The silence and the dead picker come from a source the guest never closed (guest correction, needs the core link).

## Web half digest

`site-web-sources.sha256` lists the digest of every file of `serve2` the type check of the web half reads (without `node_modules`). Before building the site: `cd ~/.cache/semio-wfc/serve2 && shasum -a 256 -c <ticket>/site-web-sources.sha256 | grep -v ': OK$'` must print nothing; after a deliberate change regenerate it from `tsc -p tsconfig.wfc-site.json --listFilesOnly`. Stylesheets and files only the bundler reads are not listed.
