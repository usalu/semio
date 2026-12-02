# 📝️ Site: volleyball.semio-tech.com

Package `@teaching/volleyball-site` at `🎓️teaching/🏐️volleyball/🌐️site/`, a static React and Tailwind site built with Vite behind the repository's tool-neutral wrapper, mirroring `@teaching/staffage-site` in structure.

## 1. Scaffolding (mirrors the staffage site)

| Path (under `🌐️site/`) | Role |
|---|---|
| `🌐️.html`, `🟦️.ts`, `🎨️.css`, `🛟️recovery/🟦️.ts` | Document without `lang`, entry (`mountVolleyball`), the semio design-system CSS chain, stale-chunk recovery |
| `🏗️builder/🌐️vite/🟦️.ts` | `VOLLEYBALL_SITE_HOST = "volleyball.semio-tech.com"`, host document, CSP (hashed inline script, `wasm-unsafe-eval`, `worker-src blob:`), `_headers`, `robots.txt`, `manifest.webmanifest`, `icon.svg`, CNAME and `.nojekyll` via `semioHostHtmlVitePlugin`; `volleyballAliases` shared with the tests |
| `📦️packages/🟦️typescript/` | `package.json` (`@teaching/volleyball-site`, `semio.app` hostKind `volleyball`, port 6074 env `TEACHING_VOLLEYBALL_PORT`), `📋️project.json` (dev, dev-site, build, test, typecheck), `📜️script.ts`, `tsconfig*.json` |
| `🎯️targets/⚛️react/` | The app |
| `🧪️tests/` | Vitest cases, one folder per case |

Registered in `🎓️teaching/package.json` (workspace), `📋️build-owners.json` and `.claude/launch.json` (`volleyball-site` on 6074 through `repo run`, `volleyball-site-native` on 6075). `🎓️teaching/bun.lock` already lists the workspace member. No third-party runtime dependency was added; React, Tailwind and Vite are the ones the staffage site uses.

Dev ports: 6074 (dev), 6075 (native prototype preview). 6081 is taken by `sourcing-react`.

## 2. Routes (hash, deep-linkable)

`#/` home · `#/simulator?d=indoor&r=OH1&s=3&sv=0&b=1&v=top&l=3d&log=u....k~t....b` · `#/systems[/indoor|beach]` · `#/techniques` · `#/techniques/<id>` · `#/rules[/indoor|beach][?rule=<id>]` · `#/lessons[/<id>]` · `#/glossary[/<term>]` · `#/settings`.

The simulator query is the complete shareable session: discipline `d`, role `r`, start rotation `s`, serving `sv`, match length `b`, view `v`, layout `l` and the decisions `log`, each `winner.serve.reception.set.outcome` (`u....k` is "we win, kill"). "Show in simulator" links on rules, lessons, systems and techniques build such a hash (`🔌️library/🔗️deeplinks`).

## 3. Modules (`🎯️targets/⚛️react/🔨️modules/`)

| Module | Role |
|---|---|
| `🪟️chrome` | Buttons, segmented radio groups, fields, notices, progress with cancel, page frame (adapted from the staffage chrome) |
| `🌐️i18n` | `en`/`de` bundles, 351 keys, German checked key by key by the compiler, no default language, `formatLength` (m/ft) |
| `💾️persistence` | Event-sourced local store (`preferences-changed`, `session-started`, `decided`, `undone`, ...) folded by a pure reducer, written through to `localStorage`, memory fallback, cross-tab `storage` events |
| `🗺️routing` | Hash routes and the simulator query codec |
| `🔌️library` | The one door to `@teaching/volleyball`: `🎬️match` (setup, `StartMatch`/`PlayRally`, incremental replay with progress and cancel, projections, log lines, legal winners), `🎬️rally` (preview and result timelines, labels, overlap guides, the reader's path), `🧊️stage` (lazy renderer, figures and player assets with progress and cancel), `🎞️timeline`, `📚️catalogs` (rules, techniques, lessons, systems, glossary), `🎯️technique-demo`, `🔗️deeplinks` |
| `🖼️board` | Accessible SVG court for formations and the setup's tappable mini court (zones are buttons) |
| `🏠️home`, `🎮️simulator`, `🔄️systems`, `🎯️techniques`, `📜️rules`, `📚️lessons`, `📖️glossary`, `⚙️settings` | The pages |
| `🎮️simulator/*` | `🛠️setup`, `🎬️stage` (view switcher, 3D host, 2D board), `⏯️transport` (clock, scrub, speed, contacts), `🗳️decisions`, `📋️panels` (score, task, log), `💬️captions` |

### Simulator behaviour

* Setup: discipline, system, role, start rotation (six buttons plus a mini court whose zones are buttons named by the role standing there), receives/serves, match length (one set, best of 3 or 5).
* The match is the rally module's (CQRS, event sourcing): the setup is `StartMatch`, each decision a `PlayRally` (`RallyChoices`); `decide` rejects an outcome that contradicts the winner, and the decision bar disables the side that cannot win and says why. Undo replays the log without its last decision and reuses every rally it holds; a shared link replays with a progress bar and a cancel button.
* The stage shows the next rally as a preview that ends at the landing of the ball, scripted by the draft choices (serve technique, reception quality, set choice, outcome); a decision plays the result from the landing on (point, side-out, rotation, the reader's walk to the next start) and the next preview follows.
* Views 1 to 7 (first person, third person, top, side, end line, broadcast, free orbit) are one radio group with the digits as shortcuts; `Space` play/pause, `R` replay, `,` and `.` previous and next contact, `O` overlap rule, `Ctrl+Z` undo.
* Layouts: wide (>= 1100 px) stage plus side panel; tablet stage over a two-column panel; phone portrait stage over a tabbed bottom panel (Play, My task, Log) with the transport and the decisions within thumb reach; phone landscape full-bleed stage with an overlay transport bar and a drawer on the thumb side. The 3D view and the 2D board show side by side where the stage is wide; the board is the accessible alternative and the fallback without WebGL or without the player asset.
* Settings: language (required first choice, the browser's language is only suggested), theme, contrast, text size, motion, units m/ft, thumb side, default stage layout; "delete all saved data".

## 4. Integration with the library

`@teaching/volleyball` modules used through `🔌️library`: `🎬️rally` (`decide`, `apply`, `planRally`, `choreograph`, the projections), `🔄️rotation` (formations, overlap rule, `playerView`), `🎞️snapshot`, `🖼️scene2d` (the board), `🎥️camera` (rigs), `🧊️scene3d` and `🧍️figures` (loaded lazily with `import.meta.glob`, so the build has no hard edge to them), `🏐️ball`. Staffage player assets (`volleyball-player`, `beach-volleyball-player`) are fetched only when the 3D view is created. Performance: the simulator, 3D host, techniques and all catalog pages are separate chunks; the renderer, the figures and the 4.5 MB player asset load on demand with a progress bar and a cancel button; the pixel ratio is capped at 2; the renderer sleeps while off screen or hidden.

## 5. Tests (`🧪️tests/`, run with `repo test-file -- <path>` or `repo run @teaching/volleyball-site:test`)

| Case | What it proves |
|---|---|
| `📄️host-document` | host constant, titles in en then de, no `lang`, CSP, headers, manifest and icons |
| `🛟️stale-chunk` | recovery bootstrap (jsdom) |
| `🗺️routes` | every route round-trips; the simulator session survives the URL (compared with `URLSearchParams`); damaged queries repair |
| `🌐️i18n` | en/de same keys and placeholders (351 keys), every key used by the source exists, key families, library captions covered, no language assumed |
| `💾️persistence` | event-sourced fold, undo equals replay, sanitising, versioned storage, blocked storage, cross-tab |
| `🎬️match` | score, rotation and server equal a numpy oracle (`🐍️.py`, 16 seeded matches); legality of outcomes checked against the library's own refusals; undo reuses rallies; progress and cancel; match end |
| `🎞️choreography` | previews and results are valid timelines for every setup, labels are known keys, overlap guides, every catalog technique demo leaves with the catalog speed |
| `♿️accessibility` | jsdom render of every page in en and de: one `h1`, landmarks, skip link, a name on every control and group, unique ids, one tab stop per radio group, live regions, keyboard (arrows, digits, Ctrl+Z); axe-core runs when installed (not part of the site) |
| `📱️viewports` | Playwright against the release build at 1440x900, 390x844, 820x1180 and 844x390: language first, every page, no horizontal scroll, 44 px touch targets (`long` level, skipped without a build) |

`🧪️tests/🎬️match/🐍️.py` is the oracle: `.venv/bin/python <path>` rewrites `🧫️fixtures/🔣️.json`.

## 6. Running

* Dev through the repo wrapper: `repo run @teaching/volleyball-site:dev` (port 6074); preview without the wrapper: the Browser pane configuration `volleyball-site-native` (port 6075).
* `repo run @teaching/volleyball-site:build` writes `dist/release` (CNAME, `.nojekyll`, `_headers`, `robots.txt`, `manifest.webmanifest`, `icon.svg`).
* `repo run @teaching/volleyball-site:typecheck` and `:test`.

## 7. Verification

* Typecheck of the whole site (sources and tests): clean (`repo typecheck`, 0 errors).
* Tests: 8 files green through `repo test-file`: host-document 6, stale-chunk 7, routes 23, persistence 11, i18n 351, match 25, choreography 40, accessibility 20 (17 structural at the quick level, 3 simulator cases at the long level, axe-core skipped with a warning because it is not installed). The viewports case ran at the long level against the release build in Chrome at 1440x900, 390x844, 820x1180 and 844x390: 4 of 4 green (language first, every page and a session, no console error, no horizontal scroll, 44 px touch targets).
* Release build: `repo run @teaching/volleyball-site:build` was blocked by a repository graph-service failure unrelated to this package (`Closed generation fragment required: unknown edgesEnv`, repeated 13 times), so the same Vite configuration was built directly (`SEMIO_BUILD_MODE=release bun x vite build --config 🏗️builder/🌐️vite/🟦️.ts --mode release`): `dist/release` holds `index.html` with the sealed CSP, `CNAME` (volleyball.semio-tech.com), `.nojekyll`, `_headers`, `robots.txt`, `manifest.webmanifest`, `icon.svg`, `favicon.svg`; the entry chunk is 596 kB, the player assets (2.5 MB indoor, 1.0 MB beach) are separate lazy chunks. The build was removed afterwards. A first release run found two real defects, both fixed: the board's inline `<style>` violated the CSP (its one rule now lives in the site CSS) and the settings link was below 44 px on touch devices.
* Visual: `🌐️site-verification/shoot.mjs <base-url> <out-dir> "<name>|<viewport>|<hash>|<scheme>|<wait-ms>|<lang>" ...` drives Chrome through `playwright-core` (viewports `desktop` 1440x900, `mobile` 390x844, `tablet` 820x1180, `landscape` 844x390). The final set is in `🗑️generated/🌐️site/` (copies in `🌐️site-verification/🗑️generated/`): `home-1440`, `home-de-390`, `setup-1440`, `sim-1440` (board), `sim3d-1440` (3D plus board), `sim-390` (phone, third person), `sim-820` (tablet), `sim-844` (landscape, first person), `tech-1440`, `tech-detail-390`, `rules-820`, `lessons-1440`, `settings-390`, `systems-1440`. The software WebGL of headless Chrome is slow, so the 3D shots show the bake in progress or a settled frame depending on the wait.

## 8. Known limits

* axe-core is not installed in the repository, so its test is skipped with a warning; the structural accessibility checks always run. Adding it as a dev dependency of the package (and `repo dependencies lock`) enables it.
* The 4.5 MB indoor player asset is loaded as plain JSON on demand; the staffage site's compressing asset plugin is not used.
* Clips the staffage player assets lack (for example `sky-ball-serve`, `roll-shot`, `overhand-pass`) fall back inside the figure sampler; the technique demos map `overhand-pass` to `overhand-set` for their timing.
* The rally module plans a rally with its drag, Magnus and float physics (10 to 50 ms each); a replay of a long shared link therefore runs with progress and cancel, and the first preview after a decision takes a moment on a slow machine.
