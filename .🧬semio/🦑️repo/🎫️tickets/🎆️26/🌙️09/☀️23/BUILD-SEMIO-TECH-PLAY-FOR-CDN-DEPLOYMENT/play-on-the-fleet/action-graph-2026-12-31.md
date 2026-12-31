# 🕸️ What builds play for Pages, 31 December 2026

Read from the checked-in project files with `action-graph.py`, not from the graph service (see gap 1). Full list: `action-graph.txt`.

- **Target:** `@semio-tech/semio-tech-play:build`, release. Output: `.cache/b/p/m/play/release/pages/play` (the families `map`, `media`, `modules` stand beside it). `:pages`, `:verify` and `:export` are steps of the same script.
- **49 tasks:** 20 preparations and engines, 28 component passes, the final `build`, which by its own description compiles nothing and assembles the pages.

| Group | Tasks | Cache |
|---|---|---|
| Browser engines (Cargo, wasm32-unknown-unknown) | surface, editor, node graph, puzzle, flow | yes |
| Host tools (Cargo, release) | plugin describe, native transpile | yes |
| Fonts | canvas font assets | **no** |
| | infinite fonts, canvas runtime assets | yes |
| Generators | catalogue, stdio format claims, assets, browser support, channel version check | yes |
| | stdio catalogue definition | **no** |
| Tools | `deps-wasm`, `deps-trunk`, `deps-wasm-opt` | **no** |
| Vite bundle | `bundle` | yes |
| Component passes (Cargo, wasm32-wasip2, then describe, transpile, `wasm-opt`) | 27 with one component, `component-pass-hub` with 46 | yes |
| Assembly | `build` | **no** |

## Where it can run

- `repo fleet run --on <worker> run <task>` runs a whole graph task on a worker, in the worker's own checkout (read: `run` is a declared capability and all 15 workers offer it). It passes the memory check with its declared budget, not with what the task really needs.
- `wasm-opt` and Node can also be lent as single commands. g1-m06, m08 and m14 do not offer `wasm-opt`.
- g1-m17 does not offer the target wasm32-unknown-unknown, so it cannot build the five browser engines.

## Gaps seen before the first run

1. **The plan does not finish.** The dry run of the target took 6,343 s on the hub and ended with exit 130, still at the inventory (attempt 4). Cause, found by `lean-builds`: the list of build owners named folders that no longer exist, and each one restarted the pass. They landed the repair at 06:17:54 and time the plan again. Blocker g1-server-3946.
2. **Six tasks are not cached.** After a warm build they run again wherever `build` runs. The canvas font task is a Cargo build; `deps-wasm` and `deps-trunk` can run `cargo install` when a tool is missing (read). None of them calls `repo tools setup` (read). So `build` on the hub could compile there, which is not allowed.
3. **`component-pass-hub` is one task with 46 components.** One machine must take all of it, and one changed component invalidates the result of all.
4. **Little room.** At 06:18 g1-m21 could grant 1,907 MB and g1-m18 2,877 MB. g1-m18 was closed again.

## Not known

Memory, disk and time of each step: no records found yet. Whether every pass compiles on live today: glTF was half on live at 04:47.

## The site is four hosts, not one

Read in `📄pages/🟦️.ts` and `🌐️host/🟦️.ts`. The build cuts the grid into four families, each with its own host. A folder with its own git exists for each of them beside `play.semio-tech.com`:

| Family | Host | Holds |
|---|---|---|
| play | play.semio-tech.com | the app, 90 tracked files, 176 MB, largest 70.5 MB |
| modules | modules.assets.semio-tech.com | the plugins and extensions |
| media | media.assets.semio-tech.com | meshes, CAD assets, images |
| map | map.assets.semio-tech.com | map data |

- So a new `play` folder alone would load plugins of 1 October. Whether they fit the new app is not known; the build publishes all four families as one cohort.
- The order names only the `play` folder. The other three are not touched without the user's word.
- The old manifest in the `play` folder names the files of all families (18,481), so it does not describe this folder. An earlier version of this page called the old site incomplete; that was wrong.
- `check-site.py <folder> <family>` checks one family. On the old `play` folder it finds one thing: no `🧾️page.json`, which the old build did not write.

## The hub task cannot succeed as declared (read, not run)

`component-pass-hub` names 46 components. `forms` has left the hub's workspace (excluded in `🌎️hub/Cargo.toml`, not in its lock), and no component crate exists for plain `norm`. The passes have to come from the real planner again (`plan-passes.ts`). Run on 31 December, 06:35, it stopped with "Release plan names no discovered component: norm". That refusal comes from the generated plug-in catalogue on this hub (22 November, not tracked), which still names `norm`; it must be made anew (`@semio-tech/s-dev-composition:generate`) before the planner can answer. The declared list in `📋️project.json` is tracked and out of date by itself.

## Size of the components, counted from the manifests

`component-closures.py`; optional dependencies are counted, so these are upper figures.

| | Own crates |
|---|---|
| 45 hub components together | 4,001 |
| in every one of them | 551 |
| in only one | 2,434 |
| one component alone | 568 (stdio-media) to 1,281 (puzzle) |
| the same, summed over all 45 | 41,159 |
| one of the 27 extensions | 539 to 835 |

- One task per component pays only when the shared crates come from the cache.
- The locks of the 27 extension workspaces lack 9 to 15 names of their closure; the hub's lacks 2 or 3 for most components. That does not make `--locked` refuse them: `live-is-whole` asked Cargo on 31 December, 06:26 to 06:31, and the hub and 26 of the 27 extension workspaces fit. Not asked: `🌎️hub/🧩️compositions/🪵️sourcing`. Several locks were renewed after that.

## The split, state 06:33

- `several-passes-share-a-workspace-stage` (3 files): the pipeline contract admits several passes in one workspace. A component named by two passes is still refused. Python counterpart: 12 of 12 cases agree. Neither the red nor the green run has taken place: both were still queued when the app ended. No types run yet, not handed over.
- The tasks themselves wait for the agreement with `lean-builds` on the keys.

## First carried component, state 06:33

`semio-hub-stdio-media-component`, source 82d293bb2f73a1e6ec0c95657e7f6638cca8a221ede6b803258b1e94b54a63bd (17,576 files, 117 MB), sent. Waits for the word of `remote-exec` for g1-m17. Command: `carried-component.sh`.

## Slips

- Two dry runs of `repo run` on live went past the hub's slot (04:30 and 06:21). Both have ended.
- The source folder was laid at 06:27 without taking the copy lock while other copies were under way.

## State at 13:35

- **Hub disk:** 22 GiB free, below the stop line of 25. No copies, no stage tests.
- **Large sample** (82d293bb…, 568 crates): refused for g1-m17, which has 1.2 GiB above its limit. It waits for g1-m21, whose attached disk images have to be cleared first.
- **Small sample:** `semio-wasm-return`, hand-written, 2 crates, digest 829355b4946d56669d7c89391f881fc7707e005c5838023a8f5c4e9eea3496fb, sent. It shows only that a carried wasm build runs and its file comes back. A second start shows whether units come from the cache. Waits for the word of `remote-exec`.
- **Keys of the split:** no answer from `lean-builds` yet.

## Does anything notice that app and plugins do not fit? (read, 13:45)

- The app of 1 October has the four hosts built in as fixed addresses (`SEMIO_PLAY_PAGE_ORIGINS`, for example `/🔌️plugin-modules` → `https://modules.assets.semio-tech.com`). Live builds them the same way (`playPageOrigins`). Neither the host nor the path names a version: `<host>/🔌️plugin-modules/<plugin>/…`.
- The build writes a catalogue with a digest for every plugin file (`🧾️catalog.json`). In TypeScript only the build and the release tests refer to it by its constant; no use in the running app was found. The modules site of 1 October has none.
- A text search for a comparison of versions or digests in the plugin host found nothing. The loader was not read line by line, and nothing was tried in a browser.
- So: app and plugins change at different moments when two repositories are pushed one after the other, and by reading nothing reports it.
- Lasting repair, proposed: each release puts its plugins below a folder named after the cohort digest, and the app asks for exactly that folder. The older folder stays for one release.

## Known breaks on live against the components of play

Names of `live-is-whole`, compared with the closures of 72 components: sequence, vcs, draw, layout and puzzle hold a broken crate; glTF's editor is in stdio-mesh only; crates of the spatial kernel or a mesh export are in 19 components (matched by name, to be narrowed). stdio-media holds none of them.

## The split: use the tasks the graph derives (read, 13:50; nothing written or tried)

The graph gives every component crate a cached task `component` (`componentBuildTargets`). Its inputs are the crate's own closure (`nativeSources`, `^nativeSources`), its descriptor, the toolchain and the wasm tools. It calls the same engine as a pass, `buildComponentClosureV1`, for one component. So play needs no pass tasks of its own: `passes[].task` can name `<crate project>:component`, one pass per component.

- **No list by hand:** the passes would be derived from the panes of play and the component crates that exist. A component without a crate then stops the derivation by name, instead of failing late as `norm` does.
- **Needed first:** `several-passes-share-a-workspace-stage` (written, not tested).

Differences between `component` and today's `component-pass-*`, each to be settled:

| | `component` | `component-pass-*` |
|---|---|---|
| Host tools | describe and transpile `:build` | `:release-tool` |
| Prerequisites | support, `deps-wasm-opt` | also fonts, `deps-wasm`, catalogue, assets |
| On one machine | one at a time (`parallelism: false`) | may overlap |
| Extra work | none | evidence for BIM on request; a fresh generation from the environment |

Not known: whether `component` builds in release mode when the release asks for it, and whether a `repo:script` task reaches a worker at all other than through `fleet run … run`.

A shared first task comes only after the count on two machines (`component-pass-keys-2026-12-31.md` of `lean-builds`).

## The small wasm job, 13:37: refused, nothing compiled

- g1-m17 accepted it and then refused: it cannot promote its tools. Exit 2, 65 s, free disk 30.21 GiB before and after, mark back. No second run.
- Cause: its unsent `🛠️emitter/🟦️.ts` (28 December) imports `descriptorEmitterPredecessorArtifactRequestV1` and `readDescriptorEmitterPredecessorReplyV1`; `🤝️release-handoff/🟦️.ts` was replaced there on 31 December, 10:00:52, by a text without them.
- g1-m11 and g1-m20 fail to promote at other imports. With `worker-readiness` since 13:42.
- `two-runs.py` runs the job and its repetition on one machine and records which crates arrive in the shared cache. `one-job-past-a-mark.py` keeps the limits itself since 13:42 (29 GiB on g1-m17, 26 on g1-m10).

## Generated plug-in catalogue

Made by `@semio-tech/s-dev-composition:generate`, excluded from git, so each machine makes its own. The hub's files are all from 22 November, 22:25. Why nobody has renewed it is not established. Anything that reads it without running the task first works with an old list.

## A folder per release for the plugins: cost (for this release if agreed)

- Measured on the modules site of 1 October: 2,156 files, 748.2 MB, of it 682.3 MB wasm; `.git` 242 MB. Nine of its 60 wasm files compress from 70.3 to 23.3 MB (0.33). Estimated: 290 MB for one release, 590 MB for two; uncompressed two would exceed GitHub's 1 GB.
- `copyBrowserArtifacts` has `gzipComponentCores`; the pages assembly sets it only for single sites (`PLAY_SITE.standalone`).
- `publishedPageUrl` gives `origin + path`, so an origin with a folder works unchanged.
- The bundle is built before the plugins, so the digest is entered at the pages assembly: into `index.html` (its name carries no digest), and handed to the workers, which cannot read the page. Replacing text in the bundled scripts would change files whose names carry their digest.
- Also needed: a clear message when the folder is missing, keeping the previous release on replacement, `installShardWorkerAssetFetch` and `rewritePublishedStyleUrls` with the new origin, a browser test.
- The first change-over still needs modules before play.

## Live at 13:37 (`live-is-whole`)

The hub workspace does not load since 09:22 (four members that do not exist); all 26 extension locks asked refuse again; the hub's store takes no uploads below 27.8 GiB of free disk (23 GiB then). The source 82d293bb… of 06:27 is older than both breaks.

## Suspected breaks against the components of play (corrected 13:50)

`live-is-whole` corrected its list. Shown broken by a compile are only `semio-renderer-wgpu-icon-export-vector` and `semio-renderer-wgpu-program-bridge`; no component of play holds them. `semio-os-directory-client`, which is in all 72, is **not** broken: it type-checked natively at 06:33, and its mend concerns a line that is left out for wasm32.

The others are readings (missing names or manifest entries), not compile results:

| Crate | Components |
|---|---|
| `semio-s-spatial-kernel-semio-mesh-export` | 11 |
| `semio-s-artifact-draw-drawing-write` | draw, layout |
| sequence-schema, sequence-v1 / vcs-v1 / puzzle5d | sequence / vcs / puzzle |

stdio-media holds none of these. Its source 82d293bb… was laid at 06:28, when Cargo accepted the hub's lock and before the hub's manifest broke at 09:22, so by reading it can be used as it is. No component of play has been compiled for wasm32-wasip2 yet.

## Second attempt of the small wasm job

Starts on g1-m10 (proposed by `remote-exec`, waits for its word) when the hub has more than 28 GiB free (23 at 13:44). Before the first run: `wave-of-crates.py` of `lean-builds`, because `cargo.log` cannot show what came from the cache.

## Two stages for the finished site (31 December)

**1. `shard-worker-stays-on-its-page-stage`** (4 files, lands alone and first). Since 508f457ff1e (22 November) `shardWorkerUrl()` asks the plugin host for the worker script in a split release; browsers refuse worker scripts of another host, so by reading no plugin starts. Now the URL stays on the page's host and takes over only the folder of the plugin page. Hand run: live wrong in 4 of 7 cases, stage right in 7, Python model agrees.

**2. `play-plugins-lie-in-a-release-folder-stage`** (15 files, needs 1).
- The plugin page is `r/<release>/…`; the release is the first 16 hex digits of a digest over all plugin files. Equal plugins keep their address.
- The bundle names a placeholder. The pages assembly enters the release into the scripts and renames each touched script and every script that refers to one, so no browser mixes releases from its cache.
- The shard worker lies in the same folder on the play page. Plugins are published compressed.
- On start the app asks for the catalogue of exactly its release. A 404 shows a message in English and German; any other failure shows nothing, because it proves nothing.
- `release-job-graph` starts its Python counterpart only through the generator so far; the test itself still has to start it once the split has corrected the list, because today the model rightly fails on `norm`.
- Hand run: names and bound app equal in TypeScript and Python. **Not run:** the official tests, types, a real bundle, a browser. The size with all plugins compressed is an estimate.
- g1-m02 (30 December) and older g1-m05, g1-m08 hold unsent versions of the Vite configuration, `📄pages/🟦️.ts` and `🟦️.tsx`; to be compared before landing.

`check-site.py` knows release folders and allows one earlier release beside the current one. The placing step must keep that earlier folder on `modules` AND on `play` (its worker).

**First change-over:** the old plugin site has 748 MB uncompressed, so it cannot stay beside the new one (GitHub's 1 GB). From the push of `modules` until the push of `play` is online, the old app finds no plugins. Order: map, media, modules, play; the last two directly after each other.

## The worker fault in a browser (31 December, 13:57, built-in browser)

`worker-origin-proof.ts` serves one worker script from two local hosts and asks for it with the address function of live and of the stage, with a release folder in the plugin address:

- live: `REFUSED: SecurityError: Failed to construct 'Worker': Script at 'http://127.0.0.1:64877/…' cannot be accessed from origin 'http://127.0.0.1:64878'.`
- stage: `STARTED: started from http://127.0.0.1:64878`

This shows the fault with the address function alone, not with a built play. The release stage has a new test: no page and no script holds or asks for a script of the old name (not run officially).

## History of the plugin repository (measured): the folder form is enough

An earlier figure here, "about 290 MB more for each release", was wrong as a general statement: git stores equal files once, whatever folder they lie in.

| Release in `modules.assets.semio-tech.com` | Wasm changed | New content, uncompressed |
|---|---|---|
| 26 September | 2 of 60 | 24 MB |
| 28 September | 5 of 60 | 31 MB |
| 1 October | 55 of 60 | 705 MB |

All four releases together take 242 MB in `.git`. So the growth depends on how many plugins really change. Compressed at the sampled ratio, a release that changes nearly all of them adds about 235 MB, one that changes a few adds about 10 MB (estimated).

What the folder form needs for this: compressing must give the same bytes for the same plugin. `compressBrowserCore` uses Node's gzip without a time or name; another version of the runtime could give other bytes. To be covered by a test.

One name per plugin content would still save room in the working site (two releases share equal plugins) and downloads for visitors who come back. Neither is needed now.

## The split, first state

- **Names:** each hub component is the project `semio-hub-<component>-component`; its task is `:component` (list of `lean-builds`: `hub-component-projects-2026-12-31.txt`, 57 projects).
- **Mode:** by reading it is in the key already, because the assembly sends every target through `targetBuildModes`. Both modes share one receipt file.
- **To write:** `passes[]` with one row per component; a `root` for the crate, because a derived task has no project file of its own; release tools as prerequisites in release mode; a test for both.
- **Workers:** one `fleet run` per component and machine; `parallelism: false` stays.
- **Blocked:** the plug-in catalogue cannot be made on live. `🧩️omitted-glb` beside `🧩️change-extensions` in glTF's `📃️document` breaks the taxonomy (on live since 04:45, with `live-is-whole`). `render-catalogue.ts <folder>` tries it without writing to live.

## `a-component-has-a-release-task-stage` (9 files)

Next to `component` the graph derives `component-release` for every component crate: the same inputs and command, the mode fixed to release, a receipt of its own (`component-release.json`), and as prerequisites the release tools, fonts, browser support and `deps-wasm-opt`. Tests extended: `🧩️component-cache` (equal to `component` except for those points; both modes stand in the key) and `🎯️source/🧪️tests/🦀️component`. Parses; **not run:** tests, types, a graph. Lands in three steps by `stage-reach.py`. Written by `stage-component-release.py`.

Left out against today's passes, to be proven: `deps-wasm`, the catalogue generator and `@semio-tech/assets:build` as prerequisites. If a component needs one of them, the first run shows it.

Next: play's list with one row per component, once the catalogue can be made.

## `a-component-has-a-release-task-stage` is withdrawn

Review by `lean-builds`: a new derived task needs a higher stamp of `component-targets`, which makes all 6,064 stored project records of the graph stale (about seven hours at the pace of 31 December). Stage removed; `stage-component-release.py` stays for the case that a stamp is raised anyway.

**Instead: play names the existing `<crate>:component` in release mode.** Only play's own record goes stale.
- The mode is in its key already (`targetBuildModes`).
- `:release-tool` is `:build` plus a record for other machines (read in `🏗️component-build/🟦️.ts`), so `component` with `:build` is enough on a worker, which makes its own tools from cached units.
- One receipt for both modes: play checks at the assembly that the receipt speaks of release products.
- Open: whether `component` gets the native generators of its crates as prerequisites. A plan of one component shows it, and a checkout without generated files proves it.

## What this release does not contain

- **The procedural site** (`procedural.semio-tech.com`) is a website of its own, built from the play folder only with `SEMIO_TECH_PLAY_SITE=procedural` (told by `change-sets`, read by them in g1-m02's unsent work). The user ordered play, so it stays out. The hand-over says so, and that g1-m02 holds 176 unsent files of it, and further ones of a second such site, "programming".
- g1-m02's unsent changes to play itself come later. They clash with the release-folder stage in five places and with live's `⚛️play-shell.tsx`; the list and the secured texts are with `change-sets` (`play-files-of-g1-m02-2026-12-31.md`).

## `several-passes-share-a-workspace-stage`, extended (9 files)

- Several passes may lie in one Cargo workspace; a component is still named only once.
- A pass may name the `component` task that the graph derives for a crate (`root`). Play refuses it when name, crate or component do not fit together.
- The pages are put together only when every output is there AND its receipt speaks of release products. This holds for the browser engines too: two of their receipts on the hub name prototype products today, and until now play would have taken them.
- Tests: new ones beside `📦️release-jobs` with a Python model they start themselves (the model ran: agrees). The release graph test writes valid receipts now. **Not run:** the Bun tests, types.
- It changes the release graph test, as the release-folder stage does. Whichever lands second is written anew by its script (`stage-passes.py`, `stage-release.py`).
- Still to come, once the catalogue works: play's list, one row per component, compared both ways with the planner.

## Note on times

Headings above once named times from 14:00 to 15:50 that were written without a look at the clock; they are removed. All of it was done between about 13:45 and 14:12 on 31 December.

## The catalogue still fails at 14:12 (measured)

`render-catalogue.ts`, exit 1, after `gltf-editor-compiles-stage` went live (13:42:39): `…/🧬️mutations/📃️document/🧩️omitted-glb violates mutation-domain duplicate emoji identity.` The folder dates from 04:45:01 on 31 December and stands beside `🧩️change-extensions` (20 December).

## The descriptors are out of date (counted on live, 14:19)

`descriptor-census.py`. The catalogue refuses every descriptor whose `executionProtocol.appChannelVersion` is not the pinned host channel, 29 (`🔖️channel-version/📌️pin`).

| Channel in the descriptor | Components |
|---|---|
| 29 (current) | 6: cad-extension-aec-building-energy, nest, raster, shooting, stdio, trinity |
| 28 / 27 / 26 / 25 | 6 / 4 / 1 / 59 |
| no descriptor | 8: acoustic, norm-eurocode-ground, norm-product-data, stdio-documents, stdio-pdf-1-4, stdio-pdf-1-7-editors, stdio-pdf-1-7-viewers, stdio-video |

- 84 components counted: 57 hub projects and 27 of play's extension passes. Not all belong to play.
- The pin was raised to 26, 27, 28 and 29 in the commits of 22, 23, 27 and 30 December (file: 29 December, 14:50).
- A descriptor comes only from building the component and asking it (`component-describe-release`, uncached, writes into the checkout). So about 78 components have to be built and described before a release.
- `staleChannel: "exclude"` would leave those plugins out of the catalogue. Not used.
- A second dry run of play (sealed graph, 1,209 s) gave no plan either: play's own record is made anew each time and does not finish within 20 minutes (`lean-builds`).

## How a descriptor gets from a worker into the repo (read, 14:20)

`semio-plugin-describe describe <component.wasm> --out <folder>` (`🛂️descriptor-emission/🦀️.rs`) starts one finished component and writes its descriptor. It needs no build and no checkout. Two ways:

1. **Carried (recommended).** Each worker builds one component with `cargo carried`; the `.wasm` comes back with its digest. Describing is a step of its own, and all descriptors go live as ONE stage that can be read before. No worker's checkout is touched.
2. **The existing task** `<crate>:component-describe-release` on the worker. It writes into that worker's live checkout, and the sync carries it on. No review before it is live, it depends on that machine's sync, and several machines hold unsent work.

Open for way 1:
- The tool itself has to be built once for this Mac platform, on a worker. `cargo carried` brings back only `.wasm` files, so the binary does not come home that way today.
- It starts the component in wasmtime, which compiles it first: memory and time for 40 MB of wasm are not known. If it is heavy, it belongs on a worker as well.
- The release checks the committed descriptor against the one it makes itself, so source and features must be the same as in the release build.

## The catalogue with the glTF mend laid over live (trial, 14:16 to about 14:20)

`render-catalogue-with-stage.ts glb-chunks-have-their-own-emoji-stage`: the name check passes. The next and only message is the refusal of 74 descriptors: 69 for an older channel, 5 missing. This is the generator's own count and replaces my "about 78", which came from a list of 84 crates and counted 8 missing ones; the generator does not name three of them, reason not looked into. Behind this refusal there may be further checks that have not run yet.

## Decisions and order, 31 December, 14:22

- **Four folders:** by word of the coordinating session, which passes on that the user leaves all decisions to us, the files in play, modules, media and map may be replaced once the release is complete and checked in a folder of its own. `git status` first, a copy of anything uncommitted, `.git` untouched, no commit, no push.
- **Order of the release:** component list from the crates → each worker builds one component and describes it in the same job → all descriptors as one stage → catalogue → bundle → pages. By reading, builds take their targets from the crates (`discoverPluginBuildTargets`), so the catalogue is not needed before.
- **Asked:** channel frozen at 29 until the release; `remote-exec` builds "describe on the worker and return the named files" with priority.
- **Measure first:** two real components one after the other. Whether the shared crates (about 540) come from the cache in the second decides whether 74 are possible.
- flow and stdio contain generated files of their own (`🤖️generated`, not tracked); a carried source must hold them, made anew. Not checked for the source of 06:28.
- `change-sets`: the rule for folder names goes into the gate; `bun taxonomy-rule.ts [stage]` in their ticket judges a stage in under a second. g1-m10 holds nothing unsent under the old glTF name.

## Generated files of stdio (checked 14:23)

- The source 82d293bb… (stdio-media) holds the only generated file its crates name, `🤖️generated/📜️catalog/🗜️.bin`. It uses `semio-hub-stdio-catalog-projection`, not `semio-hub-stdio-catalog`, whose included `🧩️composition/🦀️.rs` is not in the source.
- 12 components use a crate of the stdio catalogue: gis, stdio, stdio-bim, -binary, -cad, -image, -media, -mesh, -office, -pdf, -semio, vcs.
- The generated files on the hub are of 22 and 25 November. Before these 12 are built for the release they have to be made anew (`@semio-tech/stdio-preparation:prepare-catalog-definition` is one producer; the others are not looked up). For measuring time and memory with stdio-media the old file does no harm.

## Descriptors from the workers: the receiving side (31 December)

- `remote-exec` writes the stage "a carried build describes its component": one job builds one component, then the tool from the same source, and returns `descriptor.semio`, `descriptor.json` and `cargo.log`.
- `descriptors-to-stage.py <returned folder> <stage> [--check]` checks them against their crates and the pinned channel and writes one stage. Tried: two current descriptors accepted without a change; four planted faults refused (another component's, an old channel, an empty file, an unknown name).
- It counts 77 of 84 component crates without a current descriptor. The catalogue's generator refuses 74; the difference is not explained (crates it does not discover, or does not need).
- One source for all: root workspace with the tool, `🌎️hub`, and the 27 extension workspaces. To be laid once the hub is above 28 GiB and live compiles (document crate's manifest, new locks).
- First runs: the tiny job, stdio-media, then puzzle (1,281 own crates, the largest on paper).

## The first wasm build on a worker (31 December, g1-m10)

| | Run 1 | Run 2 |
|---|---|---|
| Start, end | 14:24:47, 14:25:04 | 14:27:34, 14:28:25 |
| Exit | 0 | 2, nothing compiled |
| Came back | `semio_wasm_return.wasm`, 14,384 bytes, a valid component (sha256 f83704527f28…), `cargo.log` | nothing |
| Free disk before, after | 32.81, 32.81 GiB | 32.77, 32.29 GiB |

- The way is proven: source by digest, wasm32-wasip2 release build, file back.
- Run 2: two jobs of g1-m02 got in while the mark was off and took the memory (2,880 of 3,072 MB free).
- **Not one of the two crates of run 1 arrived in the shared cache** in the three minutes after; the recording caught 1,359 rows of g1-m02 in the same time. Whether carried builds store their units is open and decides whether 74 components are possible. Asked: `remote-exec`.

## Plan for the 74 components (31 December)

- Channel frozen at 29 until the release (word of the coordinating session; `change-sets` guards it).
- Measure with stdio-media (568 own crates), then cad-extension-aec-building-structure (539, 537 shared, 2 new), if needed stdio-binary (594, 41 new).
- From the manifests: 72 components need 4,068 different own crates; after stdio-media 3,500 remain. Without the cache the other 71 would compile 57,512.
- Generators inside the source folder, not on live: stdio `prepare-catalog-definition`, flow `graph-generate`; TypeScript only, by reading.

**Third attempt, 14:36:41 to 14:37:45, g1-m10:** a source that prints which cache settings a carried compile gets (64d0bb33…). Not taken by the machine for about 50 s although the mark was off; nothing compiled. Hub load 100 to 107. By `remote-exec`'s counters the units of run 1 were neither asked for in the shared cache nor stored there; g1-m21, whose Rust store lies in an image, very probably did use it with carried jobs, g1-m10 and g1-m17 (plain folder) did not. Until this is settled, no large component on a plain-folder machine.

## Are the generated files fresh? (measured on the hub, 31 December; nothing written to live)

By the list of `lean-builds` (17 generators behind the 57 hub components) and stdio's two preparations. `generated-files-fresh.ts` and `stdio-generated-fresh.ts` compare live with what the generators would write today.

| | |
|---|---|
| Fresh | 14: actor-typegen, assets, schema-entity-catalog, styling-tokens, ui-axes, and the graph catalogues of jack, rewriting, drawing, flow, writer, wires, puzzle 2d, 3d, 5d |
| **Stale** | **stdio**: 3 files changed, 15 missing, all below `🗄️stdio/🤖️generated`; ui-contract: 1 TypeScript file (matters for the bundle, not for a component) |
| Not judged | the mutation schema index (tracked; the glTF rename changes it), stdio-format-claims |

- An old date says little: jack's and drawing's files go back to October and are right.
- Cost: seconds each, no compile.
- For the carried source only stdio's files have to be written anew, inside the source folder.
- A generator's script cannot be started without the graph: "Original parent Script process invocation required", even for the preview. The planning functions can be called as a library.

## 14:47 How the first two real components will be measured

- Not with the rings: `build.units.*` stays 0 for carried jobs (g1-m10, 08:00 to 14:46: 0, although it built two crates at 14:24). `remote-exec` found the same and has the reader (`units-in-window.ts`).
- With the job's own log: `carried-logs-compared.py <first log> <second log>` gives crates, how many the first job already had, Cargo's seconds and the time on the worker. Tried on the 14:24 job (2 crates, 0.94 s) and on the refused one (exit 2, no crates).
- Limit: Cargo calls a crate "not fresh" also when the compiler wrapper restored it. So the count does not show compiling. The second job (cad, 537 of 539 crates in common with the first) decides: if the machine keeps the crates, its seconds per crate fall far below those of the first; if they do not, stop and tell `remote-exec`.
- Peak memory and free disk come from `memory-of-one-machine.py` and the machine's own figures before and after.

## 15:21 The plug-in catalogue against live after the glTF rename

- The name check passes. The generator refuses 74 descriptors and nothing before them: 58 of channel 25, 1 of 26, 4 of 27, 6 of 28 (host: 29), 5 missing.
- Behind them (same generator, old descriptors left out): it runs to its end, exit 0, no further fault. One more plugin is left out there only because it depends on one of the 74.
- Limit: what the generator checks ACROSS plugins has not seen the 74. New descriptors can still bring faults of their own.
- `norm` stands in play's release list, but no crate `semio-hub-norm-component` exists, only those of its extensions. To be corrected with the new list.

## 16:35 One source for all of play's components

`~/.local/share/semio/play-whole-folder`: 30 workspaces, 83 components and the describing tool, 4,458 own crates, 91,885 files copied. Made by four scripts in this order: `whole-source.py` (15:30 to 16:33, most of it waiting for the copy line), `finish-source.py` (nothing on live had changed among these files; 18 stdio files written fresh), `lto-off-in-source.py` (29 workspaces), `overlay-in-source.py` (three unlanded stages, 12 files). Not covered: files that came NEW on live after 15:45; a missing one would show as a compile error. The older `play-media-folder` is removed; the two tiny test sources (48 KB each) stay.

## 17:33 g1-m02's unsent texts against `several-passes-share-a-workspace-stage`

Read at `~/.local/share/semio/own-texts-secured/g1-m02/` (7fa3a6a4…, 9c9c15d4…). `release-jobs`: three added functions for a standalone site of selected panes; no contradiction, can be laid over my text. Test `release-job-graph`: calls `./pass-aggregation.ts`, which is not among the secured texts, and lets an uncached task have no outputs. My stage may land over both (`ownTextsReason` in its stage.json). To take over: the idea that the declared tasks cover each planned pass exactly once and that a cached task has outputs, written anew with play's component list (pending task: two-way test against the planner).
