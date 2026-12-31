# Current-source Vite prototype smoke investigation

Read-only inspection, 2026-12-30. No server, build, or test was started.

## Launcher and cache

The site project `🎓️teaching/🏛️architecture/🧍️staffage/🌐️site/📦️packages/🟦️typescript/📋️project.json` declares `@teaching/staffage-site:dev-site`, depending on `@semio-tech/assets:build`, `@semio-tech/ui-styling-tokens:generate`, and `@teaching/staffage-dwg-rs:wasm`. Its DevSiteScript calls repository-owned `runViteBunxDev` with issued compiler admission, site config, fixed port and no runtime channels. A graph-executed dev-site target with an issued prototype build intent is the identified supported current-source route in principle. It was not run and still requires its dependencies, capacity, and storage admission.

The site config `🎓️teaching/🏛️architecture/🧍️staffage/🌐️site/🏗️builder/🌐️vite/🟦️.ts` passes its validated mode to `viteCacheDirectory`. The latter, `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🌐️vite/📂️paths/🟦️.ts`, requires prototype or release mode and `SEMIO_VITE_CACHE_DIRECTORY` as a normalized absolute path, at most 256 characters, with no control characters, strictly below the products cache partition. A ticket-owned cache is outside this partition and fails the check. Manually inventing a path inside it does not establish storage ownership or a lease: `serveViteCommandV1` in `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🌐️vite/🟦️.ts` verifies issued resource control and original mode authority, obtains managed dependency and Vite stores, uses compiler state, validates native storage paths and rechecks storage, then provides the child environment. An arbitrary environment assignment is therefore not equivalent to owned admission. No receipt should be invented.

The browser adapter `🎓️teaching/🏛️architecture/🧍️staffage/🌐️site/🧪️tests/🏠️house-viewer/🟦️.ts` accepts `TEACHING_ARCHITECTURE_STAFFAGE_URL` for a live service; otherwise it reads the selected mode entry from the site's `.🧾️store/build.json`. This can connect to an appropriately owned dev service if available; it does not itself authorize creating or reusing one. The site build receipt was absent at inspection.

## Artifacts observed

Existence is not a freshness, validity, or admission check; the graph must still assess and execute declared prerequisites.

- `🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/📤️export/🖊️dwg/staffage_dwg.wasm`: present, 207604 bytes.
- `🧰️framework/🔨️modules/🖱️ui/🎨️styling/🔤️tokens/🦀️.rs` and `🐍️.py`: present, 62402 and 25434 bytes.
- Assets output directories under `🧰️framework/🔨️modules/🖼️assets/🌱️metabolism/🔣️icons/🤖️generated` and `🧰️framework/🔨️modules/🖼️assets/🔣️icons/🤖️generated/{🖼️icons,🖼️icon_svgs,🔤️shortcodes}` exist and contain entries; `🔣️icons/🤖️generated/🪪️icon-name/🦀️.rs` exists (82289 bytes). This does not resolve the active assets build blocker.
- Workspace `node_modules` resolves Vite, React, Playwright, React Vite plugin and Tailwind Vite plugin package manifests into `.cache/b/d/m/j/df12492a533b84669c3a/node_modules`.
- `.cache/b/t/m/pw-browser` contains Firefox, WebKit and ffmpeg but no Chromium-named installation at inspection. The Playwright adapter obtains its browser cache through the repository tool registry; actual Chromium launch readiness remains unverified.
