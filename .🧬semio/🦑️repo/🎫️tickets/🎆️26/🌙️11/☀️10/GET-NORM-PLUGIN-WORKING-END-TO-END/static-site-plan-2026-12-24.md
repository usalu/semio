# Static norms site at https://norms.semio-tech.com: plan (24 December, read only)

## Verdict

**Feasible as static files, not buildable on this Mac today.** The app already runs without a Hub or server, needs no COOP/COEP, and an existing graph target builds one norm into one directory (`@semio-tech/framework-os-dev:build-din18599-react`). Two small code changes are needed before anything can go on GitHub Pages: gzip the component cores (every release core is 126 to 290 MiB, GitHub refuses files over 100 MB), and, for the 15-norm landing page, a single-host assembly (today's Play publication spreads files over four hosts). What blocks a start now: the live tree does not resolve, 19 GiB disk is free (the build cache wants at least 24), and the test runs take the memory. Two limits stay for visitors: the browser needs JSPI (Chrome/Edge 137, Firefox 153, Safari and iOS 27), and compiling a core of this size on a phone is untested and may fail.

Nothing was built or run here except read commands and `gzip` on three existing engine files. Statements are marked **[read]** (seen in the sources or records), **[web]**, or **[assumed]**.

## Steps in order

`T` = this ticket folder. Paths are relative to the repository root.

### A. Preconditions (none can be skipped)

1. Norm test runs ended, no other build running.
2. The live tree resolves: `repo cargo metadata --offline --locked --format-version=1 > /dev/null` for the root and Hub workspaces.
3. At least 35 GiB free [assumed margin]: `repo cache gc --idle` (ledger today: 5.96 GiB dependencies + 2.61 GiB rust reclaimable), then, on the owner's word, retire lane `p871e8` (about 9.5 GiB) and `~/norm-frozen` (about 3.9 GiB) (`release-plan-2026-12-23.md`, "Disk").

### B. First proof: DIN V 18599 alone, as one static directory

Change 1 (test first): `🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🔌️components/🟦️.ts:72` passes `{ gzipComponentCores: true }` to `browserArtifactVitePlugin`. Not needed to open the page locally, needed to publish it.

```sh
# 1. re-describe the one component from release bytes (dry run first; drop --go to see the steps)
bun "$T/release-redescribe.ts" norm-energy --minimum-free-gib=30 --go
# 2. one target: registry session, support, fonts, canvas assets, engines, flow, component, Vite bundle
repo --language=en --workers=off run @semio-tech/framework-os-dev:build-din18599-react --configuration=release --parallel=1
# 3. serve the output locally (a small server; book it)
repo capacity run --memory=300 --cpu=1 --language=en -- python3 -I -m http.server 8642 --bind 127.0.0.1 \
  --directory ".cache/b/p/m/vite/release/90a4384800255b6a/out"
# 4. open http://127.0.0.1:8642/ in Chrome: edit a value, checks change, 3D view draws, switch to German,
#    reload, narrow window; console and network show no failed request
```

The folder name is `sha256("os-dev:din18599:react")[:16]` (rule read in the graph plugin; the folder does not exist yet).

| Step | Memory | Disk | Time |
|---|---|---|---|
| graph planning (inside 1 and 2) | 4.5 to 5.3 GB on record | small | 10 to over 25 min; did not finish in run 12 |
| component (781 units, energy) | link peak 1.56 GiB; transpile up to about 5 GB booked [assumed] | 4 to 8 GiB [assumed] | 2,287 s for the recorded Energy release pass; link 96 s |
| fonts (871 units), engines surface 372, editor 321, graph 845, puzzle 1,587, flow (not counted) | booked 2,048 to 3,000 MB each | 4 to 8 GiB together [assumed] | not measured |
| Vite bundle | not measured | under 1 GiB [assumed] | not measured |
| local serve and check | 300 MB plus browser | 0 | minutes |

The sum of the unmeasured rows cannot be given honestly. Plan a whole quiet half day [assumed].

Puzzle and flow are in the target's prerequisites although no norm uses them (graph plugin line 333, `distribution` engine facet). Dropping them for builds whose closure has no puzzle is the cheapest saving, about 1,600 units and more.

**Beside the norm tests:** only writing changes 1 to 4 and their tests (one booked test file at a time, `--memory=300`). No `repo run`, no graph planning, no cargo.

**Why Energy and not DIN 4108:** DIN 4108 lives in the base `norm` component together with DIN 16798, ISO 16757 and VDI 3805 (216 to 290 MiB core, prototype link 2.70 GiB). `norm-energy` holds DIN V 18599 only and is the smallest recorded (132,388,037 bytes, link 1.56 GiB).

### C. Full site: 15 norms

The landing page exists: Play's pane group `standards` is exactly the 15 norms (`🏢️semio-tech/🎡️play/🔨️modules/🧩️runtime/🔣️.json`), with cards, grid on desktop, swipe on phones, English and German. Write one small site product (model: `♻️mit-bestand/🧺️demonstrator`, a static single-directory build with gzip cores) that reuses it:

2. Change 2: build Play's `bundle` with `SEMIO_TECH_PLAY_SCOPE=standards` but **without** `SEMIO_PLAY_PAGE_ORIGINS` (`🏗️builder/🌐️vite/🟦️.ts:77` sets it on every build).
3. Change 3: assemble one directory: bundle, then the runtime copy of `bindPlayRuntimeAssetsV1` restricted to the scoped targets and with gzip (it calls `playRuntimeAssetSources` for all panes and `copyBrowserArtifacts` without gzip, `📄pages/🟦️.ts:131-132`), no page split, `CNAME` = `norms.semio-tech.com`, `.nojekyll`, `index.html`, `404.html`, and a check that refuses a file of 100 MB or more or a site of 1 GB or more.
4. Change 4 (landing): warm-start no shells and keep one alive on phones (`🏠️play-landing.tsx:98` allows 4 and boots them after 4 s); the introduction counts all Play apps (`🪧️brand.ts:34`), and the name "semio Play" needs a norms name.
5. Re-describe the five (`release-redescribe.ts norm norm-energy norm-eurocode norm-eurocode-materials norm-eurocode-structural --go`), build the five components one at a time, then the site.

```sh
bun "$T/release-redescribe.ts" norm norm-energy norm-eurocode norm-eurocode-materials norm-eurocode-structural --go
repo --language=en --workers=off run <the new site target> --configuration=release --parallel=1
rsync -a --delete --exclude=.git --exclude=README.md --exclude=CNAME "<site dir>/" /Users/ueli/Documents/norms.semio-tech.com/
```

The user commits and pushes. Cost on record: five components 1,925 units, about 4.2 GiB; link peaks up to 7,739 MiB (Eurocode, may predate LTO off) and 5,767 MiB (Materials); a 3,061-unit scope was estimated at 1 to 5 h. Disk need was put at 17 to 21 GiB above the 24 GiB reserve (`release-plan-2026-12-23.md`).

`release-scope.patch` is **not** needed: it only scopes the acceptance, and its result refuses hosting by design. Keep it for the browser acceptance. `release-job-graph-font-assets.patch` only repairs a test.

## Answers with evidence

### 1. What the app consists of

[read] One norm (distribution build): `index.html`, `404.html`, `🌐️.html`, `.nojekyll`, `🛡️favicon.svg`; Vite chunks under `🧶️bundles/` (bootstrap, shell runtime, backbone worker, browser actor, see `🚚️distribution/📇️layout.json`); engine wasm (surface, editor, node graph, puzzle) and flow; fonts and canvas assets; `🔌️plugin-modules/<component>/` with `🌉️bridge.js`, the transpiled JS and `*.core*.wasm`, the shard worker, preview2 shims, `🪞️vendor`.

- Target: `build-<variant>-react` with configurations `prototype` and `release`, inferred in `🕸️graph/📥️inference/🎮️playground-targets/🟨️.mjs:325-345`; script `🚚️distribution/📜️script.ts:36`; Vite config `🧑‍💻dev/🏗️builder/🌐️vite/🟦️.ts` (copies the components at line 238).
- Inputs: registry session of the variant, browser support, fonts, canvas runtime assets, flow and engine wasm, the component closure, `@semio-tech/assets`.
- Output: `.cache/b/p/m/vite/<mode>/<hash>/out`.
- Full grid: `@semio-tech/semio-tech-play:bundle` + `pages` + `release-export` (`dist/cdn`). Four folders for four hosts (`play`, `map`, `media`, `modules.assets.semio-tech.com`; `📄pages/🌐️host/🟦️.ts:2`). Not usable as is.
- Faster prototype: the same target with `--configuration=prototype` (opt-level 1, 256 codegen units, incremental). It compiles faster but the cores are about twice as large (recorded prototype cores: 458 and 491 MB for Materials and Structural) and links need more memory. Good only for a local look, not for publishing. The Vite dev server (`serve`) is not static.

Sizes: [read] engines 2.98, 3.87 and 6.75 MB raw, gzip 1.08, 1.38 and 2.03 MB (measured on the files of 20/21 December). Fonts and JS bundle: no record.

### 2. Without a Hub or server: yes [read], not yet seen running

- The Hub is configured only by `VITE_S_HUB_URL` (`ShellHost/🔒️identity-document-ports/🪪️identity-and-directory-state/🟦️.ts:130`); the distribution build sets it from `S_HUB_URL`, else empty (`🏗️builder/🌐️vite/🟦️.ts:261`). Empty means identity `local-only` (`🔀️surface-switch/🟦️.ts:484`): no sign-in, no sockets, no hub plugin source, so no service worker is registered.
- Static builds take plugins from the bundled source (`🚀️plugin-lifecycle/🧱️lifecycle-state-and-install/🟦️.ts`), and declare no agent bridge.
- Editing runs in the page and its workers. Play panes are `ephemeral` (`🪧️brand.ts:109`): a reload restarts from the example. The single-norm build uses browser storage.
- Unavailable without a Hub: sharing, spaces, accounts, presence, inference through a Hub. Any menu entry that leads there ("Open Hub and Spaces") must be checked in the first proof [assumed to be a dead end].
- Make sure `S_HUB_URL`, `S_DATA_DIR` and any `VITE_*` are unset in the build shell.

### 3. Cross-origin isolation: not needed [read]

- Without `SharedArrayBuffer` the worker count falls to 1 (`🔑️chrome-prefs/🟦️.ts:88-95`); the heartbeat buffer is optional and messages are sent anyway (`📮️shard-client/⚙️options/🟦️.ts:17-19`).
- The CDN descriptor states `crossOriginIsolation: false` (`📤️export/🟦️.ts:51`). No `atomics` or `shared-memory` flag in `.cargo/config.toml`.
- **JSPI is required** (`🧵️shard-worker-source/🥾️worker-bootstrap-and-faults/🟦️.ts:22`): without `WebAssembly.Suspending` the worker stops with a message; there is no other path. [web] Chrome/Edge 137+, Firefox 153+, Safari and iOS 27+ ([caniuse](https://caniuse.com/wf-wasm-jspi)). Older iPhones cannot run the app.

### 4. Paths, base, MIME, CSP, hosts

- Base: the distribution build serves from `/`; Play uses `./` and resolves below its directory (`🌐️published-page/🟦️.ts`). Both fit a root site.
- Absolute hosts: Play builds inject `https://{map,media,modules}.assets.semio-tech.com` (`🏗️builder/🌐️vite/🟦️.ts:77`). Must go (change 2). The distribution build injects none. Also `https://play.semio-tech.com` as `PLAY_HOST` in the `CNAME`.
- MIME: cores are fetched as `*.wasm.gz.bin` and typed by the loader itself (`🔌️actor-loading-and-replies/🟦️.ts:132-136`, `📦️distribution/🗜️cores/🟦️.ts`), so the server type does not matter for them. Engine `.wasm` needs `application/wasm` (GitHub Pages sends it [assumed]).
- CSP: none in the generated page [read: no `csp` is passed], and GitHub Pages adds none [assumed].
- Deep links: every build copies the entry to `404.html` (`🌐️site-html/🟦️.ts:67`). `.nojekyll` is written by every build.
- Map tiles and meshes: the norm panes declare no assets, but `bundle` still lists `map-tiles` as a prerequisite (needs network once).
- Emoji folder names are URL-encoded by the browser; paths stay under 256 characters [assumed fine on Pages].

### 5. Component sizes

[read, from ticket records; no current component exists on this Mac]

| Component | Release core before optimisation | Over 100 MB raw |
|---|---|---|
| norm-energy | 132,388,037 bytes (thin LTO; the lean link may be larger; 274 MiB in another cut) | yes |
| norm-eurocode-materials | 226,991,852 bytes; 214,850,526 after metadata removal | yes |
| norm, norm-eurocode, norm-eurocode-structural | 216 to 290 MiB | yes |

Sources: `preview-and-energy-release-2026-12-04.md`, `norm-progress-and-development-speed-2026-12-02.md`, `materials-core-sections-2026-12-09.md`, `wasm-release-optimizer.md`.

Raw total about 1.1 GB, over the 1 GB limit too. [assumed] gzip reaches 2.8 to 3.5 times (the engines reach 2.8 to 2.9): energy about 40 to 50 MB, the others 65 to 110 MB, total 330 to 420 MB. A 290 MiB core at 2.8 times would still be about 108 MB: measure after the first build.

Options, in the order to use them: (1) gzip decoded in the browser, exists and is used by the demonstrator (`🏗️builder/🌐️vite/🟦️.ts:106` there); (2) if a file stays over 100 MB, gzip level 9, then split into parts joined by the loader (small change in the two loaders); (3) split the component by norm (large Rust work, also helps phones); (4) `wasm-opt -Oz` is not possible above 128 MiB on this Mac (it passed 9.8 GB of memory); symbol stripping is already on.

### 6. Only the norms

- Exists: the `standards` scope (15 cards, no other plugin in the bundle, `playViteConfig` drops the puzzle engine for scopes without puzzle), language choice, phone swipe mode, no login (local-only), no external links in the landing sources [read].
- To write: changes 1 to 4, a title and short text naming the norms, and a walk through every shell menu for entries that need a Hub or another plugin.
- Component closure of the 15 is exactly the five norm components (`release-scope-2026-12-23.md`).

### 7. Where to build

**From live, once it resolves.** It has the dependencies, the toolchain images and the unit store.

`~/norm-frozen` compiles, but has no `.cache` (tools, toolchain, unit store, engines, fonts) and only `node_modules/@semio-tech`; `🏢️semio-tech/🎡️play/node_modules` is missing. A clone of live `node_modules` carries **134 absolute links into the live tree** in its first two levels (read with `readlink`), which the no-links rule forbids: every one would have to be rewritten before use. A first `repo run` there would fill a second cache from nothing, which does not fit on the disk. Not recommended. If it must be used: clone with `cp -cR`, rewrite the absolute links, verify with `find -type l` that none points into `~/Documents/semio`, and budget a full cold build.

Ticket patches needed for this goal: none of the two; see section C.

### 8. First proof

Section B. It can run beside nothing that compiles.

### 9. Risks, ordered, with a way out

| # | Risk | Way out |
|---|---|---|
| 1 | Disk: 19 GiB free, watermark soft, the unit store evicts below 24 GiB | step A3; else a fleet worker or a second machine builds |
| 2 | Live does not resolve | wait for the machine that owns the split; do not build from frozen |
| 3 | Phone memory: compiling 126 to 290 MiB of code may crash the tab | test a real phone with the first proof; no warm start; split components per norm; say on the page that a desktop browser is needed |
| 4 | Browser without JSPI (iOS 26 and older) | a bilingual notice on the landing page before any download |
| 5 | A gzip file over 100 MB | split into parts (option 2) |
| 6 | First load of 40 to 110 MB per norm family | progress display (check it in the proof), one shell at a time, browser cache |
| 7 | Graph planning does not finish (run 12) | quiet machine; else a ticket script that calls the build driver for the named component without the graph |
| 8 | Stale descriptors elsewhere (channel 25 against 27) make the registry session refuse [not verified for one variant] | the re-describe of the selected component first; if it still refuses, take `release-scope.patch`'s stale exclusion |
| 9 | Repository growth: every publication adds some 400 MB to git history; Pages limits 1 GB per site and about 100 GB traffic a month | the user publishes rarely, or as a single-commit branch |
| 10 | The repository must be allowed to serve Pages (public, or a paid plan), and the standards content will be public | the user confirms both |

**If the full app cannot run for enough visitors:** publish the same static site for desktop Chrome/Edge/Firefox only, with a clear notice elsewhere; or publish fewer norms first (Energy, then the base four). A smaller honest fallback that works everywhere is a static page per norm showing the example, its inputs and computed checks as recorded from the native calculation, clearly labelled as not editable. That page does not exist yet and is not "working norms" in the sense of the goal.

## To decide

1. May the retired lane and `~/norm-frozen` be removed after the tests, or should another machine build?
2. First publication: Energy alone, or wait for all 15?
3. Is desktop-first with a notice on unsupported phones acceptable?

## Prepared on 24 December (supersedes the parts above that build from live)

Decision of the coordinator: the whole site, cores and TypeScript host, is built from the frozen state (app channel 26 on both sides). Live speaks 27.

### What exists

- Product `🏢️semio-tech/📕️norms`: browser gate before any download (English and German), lazy application, `standards` scope over the play landing and shell, one live shell on phones, no unasked warm boot, core download with progress and cancel, assembly into one directory with compressed cores and `404.html`, publication check. 12 tests pass in live (Ajv, node zlib and crypto as second opinions).
- Play: the shell moved to `⚛️play-shell.tsx`, `PlayLanding` takes a `product`, `playViteConfig` takes a `site`.
- `~/norms-web`: clone of `~/norm-frozen`; 401 installed packages (597 MB logical) cloned inside the store volume into `.cache/b/d/m/norms-web`; proof that no link resolves into the frozen tree or into live outside that folder. Scripts `site-tree.sh`, `site-overlay.sh` (writes `site-overlay.patch`), `site-build.sh`.
- Change 1 of section C (gzip in the playground distribution) is not made: the norms site has its own assembly and does not use that path.

### Order for Energy

1. Link `semio-hub-norm-energy-component` from `~/norm-frozen/🌎️hub` with `SEMIO_BUILD_MODE=release`, `CARGO_PROFILE_RELEASE_OPT_LEVEL=s`, `LTO=off`, `CODEGEN_UNITS=16`, `STRIP=symbols`; keep `semio_hub_norm_energy_component.wasm` in one folder.
2. `sh site-tree.sh` (after any change of the product: `sh site-overlay.sh` first).
3. `sh site-build.sh <folder> --only norm-energy`, repeated; each call runs the next pending step: preflight, transpiler, engines, fonts, modules, registry, bundle, assemble, check.
4. The site is `~/norms-web/.out/norms/site`.

### Contract between core and host, and the check that refuses

- App channel: `modules` asks the core's own `describe()` and refuses a channel other than the tree's; the registry also drops it as `stale-channel`.
- WIT: the 20 `.wit` files of `🧰️framework` are identical in live and frozen.
- Descriptor: generated from the linked core itself, into the tree only.
- No component receipts are written: the static site does not read them, and none are invented.

### Not verified

- Checked in `~/norms-web`: the 12 tests pass, `📜️script.ts` and the Vite config import with every module found, `preflight` passes (with a placeholder core file). The play changes are only syntax-checked: no type check, play's own tests not run.
- `site-build.sh` steps after `preflight` have never run. `transpiler`, `engines` and `fonts` compile Rust offline; no extracted sources of `js-component-bindgen` were found in `~/.cargo`, so an offline build may refuse and then needs a permitted fetch.
- The repo scripts may refuse to run outside the live checkout, or fetch tools into the tree; `SITE_RUNNER=repo` is the alternative.
- Cores above 128 MiB are published unoptimized. Size of the full site is unmeasured.
- No Vite bundle and no browser run yet; whether the shell still shows Hub or spaces entries is unchecked.
- Module resolution from the package folder could fall through to live `node_modules` for a package missing from the closure.

### Tools on this Mac

Present: `wasm-component-ld` and `rust-lld` (rustup), `wasm32-wasip2` target, `wasm-opt` 130, bun 1.4.2, node 24.22.3, jco 1.39.0. Absent: the built `semio-native-transpile` and the packed fonts (both are compile steps above).

## Risks cleared without a compile (24 December, 08:25)

### 1. Transpiler
- The native twin does not resolve offline: `js-component-bindgen 2.16.0` was never fetched. 34 registry crates of its lock are missing (among them `wasmparser`, `wasm-encoder`, `wit-component`, `wit-parser` 0.259.0, `wasmtime-environ 49.0.6`, `syn 3.0.10`).
- No finished native transpiler was found (the search over the whole caches was stopped unfinished).
- Not needed: the installed `@bytecodealliance/jco` 1.39.0 (jco-transpile 0.20.0, `wit-component 0.259.0` inside) carries the generator. `site-build.sh` points `SEMIO_NATIVE_TRANSPILE_BIN` at it. Proven on a tiny component through the product's own transpile function (answer 42).
- Open: jco is itself a 32-bit wasm program. Only the first real core shows that it takes 130 to 230 MB. If not: download of the 34 crates from crates.io (about 5 MB, estimate, not measured).

### 2. Engines and fonts
- All resolve offline once the frozen root `Cargo.lock` gets one missing line (`semio-ui-contract` in `semio-plugin-testing-caller`); now part of the overlay. Live has it already.
- Packages for wasm32-unknown-unknown: surface 357, editor 306, node graph 659, font tool 2. Peak memory is unmeasured; 4400 MB booked per engine.
- No engine file is committed. The cached ones (20 and 21 December) predate channel 26 (22 December 16:01): rebuild.
- `wasm-bindgen 0.2.129` and `wasm-pack 0.15.0` are in the live cargo home, `wasm-opt 130` is copied into the tree (16 MB).
- Disk: the engine builds write below `~/norms-web`. Size unknown, 15 GiB free at 08:24.

### 3. Repo scripts from `~/norms-web`
- The frozen scripts refuse a start by path ("Original parent Script process invocation required"); live accepts it.
- `repo capacity run` hands `SEMIO_WORKSPACE_ROOT` = live into the tree.
- Both fixed by `site-run.ts` and `site-build.sh`. All six scripts and the catalog preview then load; the wasm build policy of all three engines resolves. No build step has run.

### 4. Memory in the browser
- Each component core declares `--max-memory=536870912` (512 MiB, `.cargo/config.toml`). The TypeScript host sets no page or table limit; the 256 MiB `memoryBytes` shard budget is declared and not enforced there.
- A scene that needed 19.6 GB natively has to be bounded below 512 MiB, else it traps. Check the memory section of each published core; a `RUSTFLAGS` variable would silently drop the flag.

### 5. Hub entries
- Footer: "local only", no sign-in button. Spaces appear only in host mode.
- The palette command "Open hub workspace" led nowhere: new shell lock `hub`, set by the norms product. Checked by script (command present without the lock, absent with it); the two added vitest cases have not run.

## Landing page text (proposal)

| | English | Deutsch |
| --- | --- | --- |
| Title | semio Norms | semio Normen |
| Paragraph | Check building components against fifteen engineering standards in your browser. The calculations run on your device. Choose a standard to begin; the first visit to it downloads a large program, and you see the progress. | Prüfen Sie Bauteile im Browser gegen fünfzehn Ingenieurnormen. Die Berechnungen laufen auf Ihrem Gerät. Wählen Sie eine Norm; beim ersten Aufruf wird ein großes Programm geladen, und Sie sehen den Fortschritt. |
| Notice | These checks are under development. Some values have not been verified against the standard. They do not replace the printed standard or the review by a qualified engineer. Verify every result before you use it. | Die Nachweise sind in Entwicklung. Einige Werte sind nicht gegen die Norm geprüft. Sie ersetzen weder die gedruckte Norm noch die Prüfung durch eine Fachplanerin oder einen Fachplaner. Prüfen Sie jedes Ergebnis, bevor Sie es verwenden. |
| Browser | Use a current Chrome or Edge (137 or newer), Firefox (153 or newer) or Safari (27 or newer) on a desktop computer with at least 4 GB of memory. | Verwenden Sie ein aktuelles Chrome oder Edge (ab 137), Firefox (ab 153) oder Safari (ab 27) auf einem Desktop-Rechner mit mindestens 4 GB Arbeitsspeicher. |

"Building components" and "fifteen" need the user's eye.

## Open points for the publisher (no legal text written; to be confirmed by them)
- Impressum (§ 5 DDG): name, postal address, quick contact such as e-mail, register and VAT ID if they exist.
- Datenschutzerklärung (Art. 13 DSGVO): controller and contact; hosting on GitHub Pages, which logs IP addresses and involves a transfer to the USA; storage in the browser (§ 25 TDDDG); rights of visitors.
- Right to reproduce values and clauses of DIN and EN standards (DIN Media holds rights).
- Licence of the published software and notices for third-party parts.

## A new version, start to end (as run on 24 December; replaces the orders above)

`T` is this ticket folder, run from anywhere. Nothing here uses `repo` except the booking in `booked.sh`. `~/norms-web-cores` (cores), `~/norms-web/.cache/b/p/m/browser/release/modules` (transpiled modules) and `~/norms-web/.out/norms/{engines,fonts,final}` (engines, fonts, marks) are kept, so only changed cores are linked and transpiled again.

```sh
# 1  sync the norms' own folders from live into ~/norm-frozen (not while a build reads it)
sh "$T/norm-sync-all.sh"
# 2  sync the shared norm files; read the dry run first. While T/norm-shared-sync.only exists, only the files it lists come along
python3 -I "$T/norm-shared-sync.py" --dry
python3 -I "$T/norm-shared-sync.py" --rs
# 3  link the cores; cargo relinks and republishes only what changed
sh "$T/booked.sh" 5000 4 sh "$T/web-cores-all.sh" norm-energy norm norm-eurocode norm-eurocode-materials norm-eurocode-structural
# 4  only for a change of the shell or the product (TypeScript): bring it into ~/norms-web
patch -p1 -N -d ~/norms-web < "$T/<change>.patch"
# 5  transpile the new cores, assemble, check and serve ~/norms-web/.out/norms/site-final-5
sh "$T/site-final.sh"
# 6  check http://127.0.0.1:8794/ in the browser, then copy into ~/Documents/norms.semio-tech.com
sh "$T/site-publish-copy.sh"
```

| Step | Time on 24 December |
| --- | --- |
| 1, 2 sync | not measured |
| 3 cores, all five changed, one cargo run | 12:35 to 13:22 (first core 41 min, last 47 min) |
| 5 transpile, five cores, one at a time | 13:16 to 13:25 (25 to 80 s each; 272 s for the first, which waited for memory) |
| 5 registry, bundle, assemble, check | 13:25:30 to 13:27:00 (46 s, 23 s, 19 s, 1 s) |
| 6 copy | 13:33 (206 files, 238 MB, 0 differing) |

- `site-final.sh --wait --since HH:MM` beside step 3 gives partial sites on port 8781 and up. Use it only when all five cores will be linked anew: it waits for a core newer than that time from each of them.
- A change of an engine (surface, editor, graph) or of the fonts needs `sh "$T/site-build.sh" ~/norms-web-cores surface editor graph fonts --force` before step 5.
- `~/norms-web` is a clone of one frozen state: step 1 does not change its TypeScript.
- Disk: step 3 ends below 15,000 MB free, step 5 below 15,200 MB. On 24 December the run started with 24.9 GB free; the lowest seen was 17.0 GB.
