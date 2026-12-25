# Static site lane: forms.semio-tech.com (25 December 2026)

## Module (live): `🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site`, parameterised by `🎛️sites/🔣️.json` (forms, flow; raster needs one entry)
- `📦️pack`: wasm above 20 MB gzipped and split into `semio-parts/`, routes prepended to every script, boot script in the pages, licence notices.
- `🛰️routes`: `/semio-backbone` and `/semio-blob` from IndexedDB, split files joined with streaming gzip. A write from a tab that has not seen the latest revision gets 409.
- `🚀️boot` (texts `🔣️.json`, en and de): capability check, byte progress, retry, notice when a second tab is open.
- `🟦️.ts` publication: head metadata, 404, `.nojekyll`, checkout guard, journalled swap, content check (split files are joined, checked against their digest and scanned).
- `🗄️host`: GitHub Pages stand-in. Command: `static-site <site> <dist> <checkout>` or `static-site serve <folder> [port]` in `🧑‍💻dev/📦️packages/🟦️typescript`.
- Ported from the raster ticket's scripts; theirs are untouched. Not ported: the built-JavaScript check for data folder and static switch.

## Data folder
The copy keeps its frozen framework (coordinator's decision): `S_DATA_DIR=/semio` and the module's IndexedDB routes. The live `/@browser` store spans store worker and shell UI, so it was not ported. `site-refresh.sh` is not to be run.

## Engines
The shell loads engines on demand; the node graph is linked statically. Forms uses a `TextEditor` scene and `Canvas2d` (no wasm session): editor + graph.
Omission ported into the copy (TypeScript/JSON): `⚙️engine/🧭️omission`, `🪝️host-ports/🕸️wasm-bindings`, the Vite builder, `🚚️distribution/🧩️engines` (new in live too, with test) and `⚙️inputs`. With `SEMIO_SITE_ENGINES=editor,graph` the copy's build requests 2 engine packages and no flow package; surface, puzzle and flow imports are stubbed (checked in both trees).

## Copy `/private/tmp/claude-501/formsapp`
Raster patches: `skip-wasm-opt`, `transpile-receipt-optimization`, `static-site-shell`, `static-blob-want`.
Surface paint split (the Flow ticket's two scripts, copied as `split-surface-paint-*-forms.py`, applied): without it the graph engine is refused, `semio-framework-surface-paint` 4898 of 4000 lines. The forms component does not depend on that crate (manifest closure), so its build is not invalidated.

## Chain (not run; dry run with a stub `repo`: stops on failure, resumes, retries exit 75)
`sh site-chain-copy.sh [scratch checkout]`, logs in `🗑️generated/site`; a stage with `EXIT 0` is kept, exit 75 is retried for up to an hour.
dependencies, wasm tools, lock update (framework, hub), describe tool, transpile, describe, catalogue, session, editor and graph wasm, support, fonts, runtime assets, assets, component pass, bundle, static-site.
The separate release component compile is gone: describe and pass compile in their own lanes. No stage plans the graph. `site-stage.ts` is the Flow ticket's current runner (native owner commands) with `{hostPlatform}` filled in.
If the component pass fails on the 201 MB optimizer bound, rerun with `SEMIO_WASM_OPT=0`. A release build needs 14 GB free.

## State of the copy (25 December)
- Cloned from the Flow copy: editor wasm, native transpiler, wasm-bindgen 0.2.129. `site-reuse.ts` compares real inputs (`site-closure.ts`: manifest closure, admission source closure, build-script folders, lock rows) and skips Rust-store entries.
- Taken from the Flow copy for the node graph: NodeGraph, DAG host and board sources, root and framework `Cargo.lock`. Kept the copy's `ui/scene block-list` (the forms component compiles it); it alone makes describe-tool and graph differ.
- Omitted engines now resolve to the file their bundle-layout chunk names (without that the bundle refuses an unowned chunk); ported to the copy, also fixed live. Flow's own catalog mechanism was not taken: it keeps flow-core in.
- Flow fixes taken: describe, session and tool sync through `site-launch.ts`; lock update also for the root workspace.
- Size audit (`audit-release-admission.ts`, trees from `site-closure.ts tree`): copy refused only `forms-commands` (47 of 32 files). Live: split off `…-commands-exchange` (13 commands); 32 of 32 remain. Not compiled. Copy needs that forms sync. Live also has a framework refusal outside forms: `semio-plugin-decl-views` 262487 of 262144 bytes.
- Stages that still compile Rust: describe-tool, describe, component pass, graph wasm, font assets, fonts.

## Later (25 December)
- `site-reuse.ts` has one declared exception (block-list, both SHA-256, graph-wasm only). graph-wasm and fonts cloned; font-assets then is not run.
- describe-tool is not cloned: its publication names the Flow workspace (`inspectCompletedCargoRetainedWorkspaceV1` calls it foreign) and was recorded with the other block-list, so the describe stage would rebuild it. No receipt was altered.
- `copy-patches/5.patch` (applied to the copy): history views move to `semio-plugin-decl-history-view`; lands in live to clear the 343-byte refusal. `copy-sync.sh` now skips patches already applied.
- Copy synced; size audit of the forms closure there: 0 refusals. Stages that still compile: describe-tool, describe, component pass.

## After the first working site (25 December)
- `static-site serve` declares itself a service (`holdStaticSite`), so the watchdog does not end it; `serve-site.ts` removed.
- Publication: `--dry-run` (writes nothing in the checkout); one command `sh publish-forms.sh [--dry-run]`. Dry run on the real checkout: write 1252, replace 0, remove 0; 86.8 MB.
- `omit`: now also refuses leaving out a part of a split file. Flow omits only `🖼️assets/📦️packages/` (config files); more needs a built Flow bundle. Exact derivation from the build is not possible: asset URLs are composed at run time.
- `distributionSourceName` extracted and tested; `🚚️distribution/🔗️linkage` runs before staging (forms entry in the copy: 1917 modules, 0 problems, 5 s).
- Memory cancel: not reproduced. The capture alone over the real 298 MB output peaked at 103 MB RSS and reads in 64 KiB chunks; no mapping found, no warden record left. Needs the alarm record of the cancelled run.
- Chain mounts the products partition first, by running the `support` stage when it is not mounted. `site-mount.ts` (launcher route) is unused: it sat in `playground:stage:generated` for 25 minutes.
- Tests: static-site publication 10 pass, linkage 1 pass, source names 1 pass. The copy does not have these live changes.

## Ran
- After the stub-path change the omission and engine tests were not run again through the runner; a script showed all six engine specifiers owned by a layout chunk in the copy.
- `repo test-file`: static-site publication 6 pass, browser file 6 pass (3 unit, 3 in Chrome: reload, two tabs, deep link, retry), distribution engines 1 pass, engine omission 4 pass, play site selection 2 pass.
- The earlier 420 s deadline: the hook that started Chrome timed out after the default 5 s and left the browser open. Hooks now have 60 s and always close browser and server.

## Not verified
Rust, catalogue, engine and Vite builds; the real forms shell on the routes or the browser data folder; its behaviour with two tabs; Safari and Firefox; a full browser quota; typecheck of the new files.
