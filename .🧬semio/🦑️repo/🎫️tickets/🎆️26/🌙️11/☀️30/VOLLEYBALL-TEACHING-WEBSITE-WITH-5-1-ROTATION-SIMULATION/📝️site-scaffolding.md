# Site scaffolding of a teaching website (mirror for `volleyball.semio-tech.com`)

Read-only research. Reference site: `🎓️teaching/🏛️architecture/🧍️staffage/🌐️site` (package `@teaching/staffage-site`). No repository file was edited.

## 1. The reference site: `@teaching/staffage-site`

Root of the site: `/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🌐️site`

| Path | Role |
|---|---|
| `🌐️.html` | Source document. No `lang` attribute (the app sets it once the reader's language is known). Title is bilingual in the source: `Architectural Staffage Archive · Archiv architektonischer Staffage`. Body is `<div id="root">` plus `<script type="module" src="./🟦️.ts">`. |
| `🟦️.ts` | Entry. Imports `./🛟️recovery/🟦️.ts` (`STALE_CHUNK_MOUNTED_EVENT`), `./🎨️.css`, and `mountArchive` from `@teaching/staffage-react/app`. Calls `mountArchive(root)`, then dispatches the mounted event. |
| `🎨️.css` | `@import "../../../../🧰️framework/🔨️modules/🖱️ui/🧵️styles/🎨️.css";` then `@source "../🎯️targets/⚛️react";` and `@source not` rules excluding `🧪️tests`, `🧫️fixtures`, `🧫️examples`, `📖️stories`, `🎭️e2e`, `*.feature`, `*.stories.*`, `*.story.*`, `*.mdx`. |
| `🛟️recovery/🟦️.ts` | Stale-chunk recovery: constants `STALE_CHUNK_ENTRY_ID`, `STALE_CHUNK_MOUNTED_EVENT`, `STALE_CHUNK_BOOT_SCRIPT` (inline script that reloads once on a failed module load). Reusable as-is for another site. |
| `🏗️builder/🌐️vite/🟦️.ts` | Vite config (details in section 3). |
| `🏗️builder/🌐️vite/🌐️cast-stub.ts` | Browser stand-in for the Node cast exporter. |
| `📦️packages/🟦️typescript/` | The runnable package (see below). |
| `🧪️tests/<case>/🟦️.ts` (+ `🥒️.feature` in some) | Vitest cases, one folder per case. Example: `🧪️tests/📄️host-document/🟦️.ts`. |

Package: `📦️packages/🟦️typescript/package.json` (verbatim core):

```json
{
  "name": "@teaching/staffage-site",
  "type": "module",
  "private": true,
  "scripts": { "build": "repo run @teaching/staffage-site:build", "dev": "repo run @teaching/staffage-site:dev", "test": "repo run @teaching/staffage-site:test", "typecheck": "repo run @teaching/staffage-site:typecheck" },
  "dependencies": { "@teaching/staffage": "workspace:*", "@teaching/staffage-react": "workspace:*" },
  "devDependencies": { "@semio-tech/ui-styling": "workspace:*", "@tailwindcss/vite": "^4.1.18", "@vitejs/plugin-react": "^5.1.2", "typescript": "^5.9.3", "vite": "^7.3.1", "vitest": "^4.0.17", "@semio-tech/process": "workspace:*" },
  "license": "AGPL-3.0-or-later",
  "bundleKind": "application",
  "semio": { "app": { "kind": "architecture-staffage", "aliases": ["architecture-staffage"], "packageRoot": "🎓️teaching/🏛️architecture/🧍️staffage/🌐️site", "corePackage": "@teaching/staffage", "hostKind": "architecture-staffage", "port": { "dev": 6071, "env": "TEACHING_ARCHITECTURE_STAFFAGE_PORT" } } },
  "nx": { "includedScripts": [] }
}
```

Other files in the package: `📜️script.ts`, `📋️project.json`, `tsconfig.json`, `tsconfig.site.json`, `dist/release/` (build output, includes `CNAME`, `.nojekyll`, `_headers`, `robots.txt`, `manifest.webmanifest`, `404.html`).

`tsconfig.json` (package): extends `../../../../../../tsconfig.json`, `types: ["bun","react","react-dom","vite/client"]`, `paths` map `@teaching/staffage-react/app`, `@teaching/staffage-react`, `@teaching/staffage` to relative source files. `include` lists `./📜️script.ts`, `../../🟦️.ts`, `../../🛟️recovery/**/*.ts`, `../../🏗️builder/**/*.ts`, `../../🧪️tests/**/*.ts`.

`tsconfig.site.json`: extends `./tsconfig.json`, includes only the entry, recovery and `🏗️builder/🌐️vite/🟦️.ts` (used by the `build` closure).

### Project targets (`📋️project.json`)

`$schema` points to `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧬️schema/📋️project/🔣️.json`. Every target uses `"executor": "repo:script"` and `"command": "repo ./📜️script.ts <verb>"` with `cwd` set to the package directory and `dependsOn` on `@semio-tech/assets:build`, `@semio-tech/ui-styling-tokens:generate`, `@teaching/staffage-dwg-rs:wasm`.

| Target | Command | Notes |
|---|---|---|
| `dev` | `repo ./📜️script.ts dev` | `continuous: true`, `cache: false`, dashboard port 6071, env `TEACHING_ARCHITECTURE_STAFFAGE_WATCH=off` as flag `steady` |
| `dev-site` | `repo ./📜️script.ts dev-site` | same as `dev` (both are the same class) |
| `build` | `repo ./📜️script.ts build` | `cache: true`, outputs `{projectRoot}/.🧾️store/build.json`, `inputs: default + externalDependencies + @semio-tech/assets + tailwindScan` |
| `test` | `repo ./📜️script.ts test` | `cache: true`, `inputs: default, testEnv` (env `SEMIO_TEST_LEVEL`, `SEMIO_TEST_BUDGET_MS`) |
| `typecheck` | `repo ./📜️script.ts typecheck` | compiles `tsconfig.json` |

`metadata.semio.vitestConfigs`: `["{projectRoot}/../../🧪️tests/🎚️config/🟦️.ts"]`.

`📜️script.ts` is a `ScriptRouter` with `dev`, `dev-site`, `build`, `test [quick|long|exhaustive]`, `typecheck`. `dev` runs `runViteBunxDev(... { config: "../../🏗️builder/🌐️vite/🟦️.ts", portEnv: playgroundPortEnv("architecture-staffage"), defaultPort: playgroundDevPortString("architecture-staffage"), fixedPort: true })`. `build` runs `buildViteArtifact({ owner: "architecture-staffage:site", ... })`. `test` runs `runVitest(root, ["--configLoader","native",...rest], "../../🧪️tests/🎚️config/🟦️.ts")`.

Test config `🧪️tests/🎚️config/🟦️.ts`: vitest `environment: "node"`, `include: ["../../🧪️tests/*/🟦️.ts"]`, `passWithNoTests: false`.

### Vite config, wrapped behind a tool-neutral interface

`🏗️builder/🌐️vite/🟦️.ts` imports only from the framework, never from `vite` directly. The wrapping is:

- `defineOwnedBuildConfigFactory(({ command, mode }) => ({...}))` from `🧰️framework/🔨️modules/🖱️ui/🎯️targets/⚛️react/📦️packages/🟦️typescript/🛠️build-tooling/🟦️.ts`.
- Build options come from `semioViteBuild(undefined, buildModePolicy(readBuildMode(mode)))` (`🧰️framework/🔨️modules/🖱️ui/🎨️styling/📦️packages/🟦️typescript/🏗️builder/🌐️vite/🟦️.ts`), then `playgroundStaticSiteBuildOptions({... outDir: "<package>/dist/<mode>"})`.
- Plugins used: `semioHostHtmlVitePlugin(repoRoot, staffageHostDocument)` (host HTML, CNAME, favicons, static deploy markers), `semioEmojiIndexHtmlVitePlugin`, `semioReferencedAssetsVitePlugin`, `semioServeCloseVitePlugin`, `semioServeUpgradeVitePlugin`, `uiTailwindBuildPlugins()`, `uiReactBuildPlugin()`, plus site-local `staffageReleaseDocumentVitePlugin()` which writes `robots.txt`, `_headers`, `manifest.webmanifest` at `closeBundle`.
- `cacheDir: viteCacheDirectory(repoRoot, {...process.env, SEMIO_BUILD_MODE: readBuildMode(mode)})`.
- Dev watch: `staffageDevWatchOptions(process.platform, process.env.TEACHING_ARCHITECTURE_STAFFAGE_WATCH)` (macOS uses non-FSEvents watchers).

Domain constant and CNAME (verbatim):

```ts
export const STAFFAGE_SITE_HOST = "staffage.semio-tech.com";
```

`staticDeployMarkerVitePlugins(cnameHost)` (in `🧰️framework/🔨️modules/🖱️ui/🎨️styling/🏗️builder/🌐️vite/🌐️site-html/🟦️.ts`) writes `CNAME` and `.nojekyll` into the output at `closeBundle`. The host document spec is `staffageHostDocument: SemioHostHtmlSpec = { cnameHost, title: [{lang:"en",...},{lang:"de",...}], entry: "./🟦️.ts", loading: {...}, noscript: [{lang:"en", text:"This site needs JavaScript."},{lang:"de", text:"Diese Seite braucht JavaScript."}] }`.

Headers written as `_headers` (`STAFFAGE_SITE_HEADERS`): `/*` nosniff, `X-Frame-Options: DENY`, `frame-ancestors 'none'`, `Referrer-Policy: no-referrer`; `/assets/*` `max-age=31536000, immutable`; `/`, `/index.html`, `/404.html` `no-cache`.

CSP is computed by `staffageContentSecurityPolicy(html)` (hashes inline scripts, `'wasm-unsafe-eval'`, `default-src 'self'`, `object-src 'none'`, `base-uri 'none'`, `form-action 'self'`). Release meta tags (description en/de, theme-color light `#f7f3e3` / dark `#001117`, manifest link) are injected by `staffageReleaseHtml`.

Path aliases used by Vite (`resolve.alias`), relative to the repo: `@teaching/staffage-react/app`, `@teaching/staffage-react`, `@teaching/staffage`, `@semio-tech/ui-react`, `@semio-tech/ui-react/chrome`, `@semio-tech/ui-react/i18n`, `@semio-tech/ui-react/introduction`, `@semio-tech/framework`. `resolve.dedupe: ["react","react-dom"]`.

### Ports

| Port | Use | Source |
|---|---|---|
| 6071 | staffage dev (fixed, `TEACHING_ARCHITECTURE_STAFFAGE_PORT`) | `package.json` `semio.app.port.dev`, `project.json` dashboard ready |
| 6072 | staffage prototype, native (`launch.json` `staffage-site-native`) | `.claude/launch.json` |
| 6073 | staffage release static server (`staffage-site-release`) | `.claude/launch.json` |
| 6033 | play dev/serve (`SEMIO_TECH_PLAY_PORT`) | `🏢️semio-tech/🎡️play/📋️project.json` |
| 6061 / 6062 / 6063 | architecture course native dev / CDN / rehearsal | `.claude/launch.json` |

Pick the next free port in the 60xx range for the volleyball site and grep `.claude/launch.json` and every `package.json` `semio.app.port` before choosing one.

## 2. Workspace and project registration

- Root `package.json` `workspaces` lists only the framework packages (`🧰️framework/...`). Teaching does not appear there.
- The teaching subject is its own Bun workspace: `🎓️teaching/package.json` (`"name": "semio-teaching-workspace"`), with its own `bun.lock` and `node_modules`. Its `workspaces` array lists framework entries as `../🧰️framework/...` and teaching packages by relative path, for example:
  ```json
  "🏛️architecture/🧍️staffage/🌐️site/📦️packages/🟦️typescript",
  "🏛️architecture/🧍️staffage/🎯️targets/⚛️react/📦️packages/🟦️typescript",
  "🏛️architecture/🧍️staffage/📦️packages/🟦️typescript"
  ```
  To add a volleyball subject, add `"🏐️volleyball/<...>/📦️packages/🟦️typescript"` entries here (teaching is not yet listed as a glob, so each package must be listed explicitly). It also has `dependencies`/`devDependencies` on `@semio-tech/process`, `@semio-tech/ui-styling`, `@semio-tech/repo-lib`, `@semio-tech/course`, `@semio-tech/assets`.
- nx discovery: `nx.json` `plugins` includes `./🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🟨️.mjs` with `"include": ["📋️project.json"]`. Any `📋️project.json` in a workspace member is discovered. No `nx.json` edit is needed.
- `📋️build-owners.json` (`{ version, owners: [...], catalogProviders }`, owners is a 5139-entry list) needs one entry per project. Format, verbatim for the staffage site:
  ```json
  {"name": "@teaching/staffage-site", "root": "🎓️teaching/🏛️architecture/🧍️staffage/🌐️site/📦️packages/🟦️typescript", "manifest": "🎓️teaching/🏛️architecture/🧍️staffage/🌐️site/📦️packages/🟦️typescript/📋️project.json", "packages": ["@teaching/staffage-site"]}
  ```
  Also entries for `@teaching/staffage`, `@teaching/staffage-react`, and the `dwg` Rust crate.
- `🔒️dependencies.json` is the external-dependency inventory (`schemaVersion`, `generatedAt`, `commit`, `entries[]` with `ecosystem`, `name`, `version`, `kinds`, `users`, `productionReachable`). Workspace packages are not listed. Only new third-party packages need entries; the staffage site uses existing ones (vite, react, tailwind, vitest, typescript, jsdom).
- Root `tsconfig.json` includes `**/*.ts` and `**/*.tsx`, excludes `**/dist/**`, `**/🗑️generated/**`, `.🧬semio/🦑️repo/🎫️tickets/**`, so new files are typechecked automatically.
- Cargo: `🎓️teaching/Cargo.toml` has a `members` array. Only the staffage DWG crate (`🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/📤️export/🖊️dwg/📦️packages/🦀️rust`) is Rust-related, so a Rust-free volleyball site needs no Cargo entry.
- Checked-in `.github/workflows/` has no staffage or play workflow. Only `architecture-course.yml` (GitHub Pages), `acceptance.yml`, `build-system.yml`, `dashboard.yml`. `build-system.yml` line 63 mentions the course workflow as separate.

## 3. `.claude/launch.json` entries (verbatim)

File: `/Users/ueli/Documents/semio/.claude/launch.json`

```json
{
  "name": "staffage-site",
  "runtimeExecutable": "repo",
  "runtimeArgs": ["run", "@teaching/staffage-site:dev"],
  "port": 6071
},
{
  "name": "staffage-site-native",
  "runtimeExecutable": "sh",
  "runtimeArgs": ["-c", "cd '/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🌐️site/📦️packages/🟦️typescript' && SEMIO_BUILD_MODE=prototype SEMIO_VITE_CACHE_DIRECTORY=/Users/ueli/Documents/semio/.cache/b/p/m/staffage-preview-vite exec \"$(ls ~/Library/Caches/semio/runtimes/bun/*/bun | head -1)\" x vite --config '../../🏗️builder/🌐️vite/🟦️.ts' --mode prototype --port 6072 --strictPort"],
  "port": 6072
},
{
  "name": "staffage-site-release",
  "runtimeExecutable": "sh",
  "runtimeArgs": ["-c", "exec \"$(ls ~/Library/Caches/semio/runtimes/bun/*/bun | head -1)\" '/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️17/STAFFAGE-WEBSITE-CDN-REDEPLOY-READINESS/serve.mjs' '/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🌐️site/📦️packages/🟦️typescript/dist/release' 6073"],
  "port": 6073
}
```

The `repo run` form is the portable one. The `sh -c ... bun x vite` form is a native shortcut, and the release entry serves a built `dist/release` through a ticket's `serve.mjs`. For volleyball, mirror `staffage-site` (repo run) first. Each entry sits inside `configurations` in the file, with the top-level `"version": "0.0.1"`.

## 4. semio-tech subdomains and the play site

- Domain pattern: `play.semio-tech.com` (app) and `*.assets.semio-tech.com` (asset hosts, for example `modules.assets.semio-tech.com`, `media.assets.semio-tech.com`, `map.assets.semio-tech.com`, `json.schemas.assets.semio-tech.com`). Source: `🏢️semio-tech/🎡️play/🔨️modules/🧩️runtime/🔣️.json` (`"host": "play.semio-tech.com"`), `🏢️semio-tech/🎡️play/🔨️modules/📦️site/📄pages/🟦️.ts` (`PLAY_ASSET_PAGE_SUFFIX = "assets.semio-tech.com"`).
- Play package: `🏢️semio-tech/🎡️play/package.json`, name `@semio-tech/semio-tech-play`. Targets (`📋️project.json`): `dev`/`serve` (port 6033, env `SEMIO_TECH_PLAY_PORT`), `build` (`repo ./🔨️modules/📦️site/📜️script.ts build`), `test`, `test-e2e`, `test-release`, `test-release-routing`, `release-export` and `release-verify` (`🔨️modules/📦️site/📜️script.ts export|verify`).
- Deployment: `build` produces CDN pages split into families `map`, `media`, `modules` (`PLAY_PAGE_FAMILIES`). There is no play CNAME writer found and no GitHub workflow for play in this checkout. Treat the play release as manual CDN publication through `release-export`.
- Shared brand: `🏢️semio-tech/🎡️play/🪧️brand.ts` defines `SEMIO_TECH_PLAY_LOGO_SVG` and `playPaneBrand(...)` with `locks: { terminology: "native", themeId: "semio" }`, `ephemeral: true`. The logo colours are the semio palette: `#001117` (dark), `#fa9500` (tertiary), `#ff344f` (primary), `#34d1bf` (secondary), `#f7f3e3` (light). Play's `🎨️globals.css` imports `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎨️.css`. Its `🌐️.html` sets `<html lang="en">` (the staffage site sets none).
- Play resolves locale with `resolvePlayLocale(stored, requested)`: stored `en|de`, else browser languages, else `null` (then asks).

No `semio-tech.com` shared DNS or CNAME config file exists in the repo for play or staffage beyond the build-written `CNAME` and the host constants above.

## 5. Shared UI, i18n, accessibility, design tokens

Shared UI framework: `🧰️framework/🔨️modules/🖱️ui/` (`@semio-tech/ui-react`, `@semio-tech/ui-styling`, `@semio-tech/ui-styling-tokens`).

- React chrome consumed by the site app `🎯️targets/⚛️react/📦️packages/🟦️typescript/📚️app/🟦️.tsx`: `import { DEFAULT_UI_DRIVER, Navbar, Surface, SurfaceScope, UI_AVAILABLE_HEIGHT, bootstrapElementsSurfaceChromeDocument, elementsSurfaceDeviceForMatches, navbarFillItem, useElementsSurfaceChrome, useMediaQuery, type NavbarItem } from "@semio-tech/ui-react/chrome";`. Alias target: `🧰️framework/🔨️modules/🖱️ui/🎯️targets/⚛️react/🪟️chrome/🟦️.ts`.
- Site-local primitives: `🎯️targets/⚛️react/🔨️modules/🪟️chrome/🟦️.tsx` exports `Bar, Button, ButtonLink, Segmented, SharedBorderRow, SharedBorderRowCell, asCells, cn`. Breakpoints in `🔨️modules/🥞️levels/🟦️.tsx`.
- Styling chain: `🎨️.css` (site) imports `🧰️framework/🔨️modules/🖱️ui/🧵️styles/🎨️.css`, which imports `🎨️styling/🖌️ui/🎨️.css` and `🌐️globals/🎨️.css`. Palette CSS `🎨️styling/🎨️palette/🎨️.css` (generated from `🎨️styling/🔣️.json` by `repo ./📜️script.ts generate`) defines `@font-face` for Anta, Kelly Slab, Share Tech Mono under `/🖼️assets/🔤️fonts/...`. Theme `🎨️styling/🌓️theme/🎨️.css` has `:root` tokens.
- Canonical tokens: `🧰️framework/🔨️modules/🖱️ui/🎨️styling/🔣️.json` (`"version": 2`, `colors`, `spacing` such as `compact: 0.2rem`, `touch: 0.275rem`, fonts). Key values: primary `#ff344f`, secondary `#34d1bf`, tertiary `#fa9500`, warning `#fccf05`, success `#7eb77f`, danger `#a60009`, dark `#001117`, light `#f7f3e3`. Token codegen is the `@semio-tech/ui-styling-tokens:generate` target, which every staffage target depends on. Tailwind utilities used by the app: `bg-background`, `text-foreground`, `gap-double`, `px-double`, `py-single`, `font-serif`.
- Surface-level attributes set by the app: `data-motion`, `data-playful`, `data-staffage-phone`, `lang`.
- i18n: `🎯️targets/⚛️react/🔨️modules/🌐️i18n/🟦️.ts`. Bundles `🔠️english/🟦️.ts` and `🔡️german/🟦️.ts`. German is checked key for key against English by the compiler (`type Key = keyof typeof ENGLISH`, `BUNDLES: Record<Language, Record<Key,string>>`). `OFFERED = LANGUAGES` (from `@teaching/staffage`, English first). `resolveLanguage(stored, browser)` returns `{language, source: "stored"|"browser"|"none"}`; with `none` the app shows `LanguageGate` which renders `inEveryLanguage("brand.title")` (en then de) and one button per offered language. Counts are written `"Label: n"`. `translator(language)(key, params)` replaces `{name}`. Catalog text is `{ en, de }`.
- Accessibility: every language-tagged block carries `lang`; the document has no `lang` until chosen; `noscript` and loading text are bilingual; `theme-color` meta for light and dark; `manifest.webmanifest`; `robots.txt`; CSP `frame-ancestors 'none'`. The app's touch-target rules: coarse pointers get tablet touch sizes at all widths.
- Customisable UI: themes `system|light|dark` via `THEMES` and `preferences` in `💾️persistence`.

## 6. Tests: exact names

- Site tests: `repo run @teaching/staffage-site:test`, or `repo ./📜️script.ts test [quick|long|exhaustive]` from the package directory. Level comes from `SEMIO_TEST_LEVEL` (`resolveTestLevel(segments, "quick")`).
- React target tests: `repo run @teaching/staffage-react:test` (`🎯️targets/⚛️react/📦️packages/🟦️typescript/📋️project.json`).
- Package tests: `@teaching/staffage:test` (`📦️packages/🟦️typescript`).
- Typecheck: `@teaching/staffage-site:typecheck`, `@teaching/staffage-react:typecheck`.
- Build: `@teaching/staffage-site:build` (outputs `dist/<mode>`, release mode = `dist/release`).
- Repo MCP build tools `run` and `test` take project and target; `project = @teaching/staffage-site`, `target = test` (or `dev`, `build`, `typecheck`) map to `repo run @teaching/staffage-site:<target>`. I did not invoke them (read-only research).

## 7. Scaffold checklist for `🎓️teaching/🏐️volleyball/`

1. Mirror `🌐️site` as `🎓️teaching/🏐️volleyball/🌐️site/📦️packages/🟦️typescript` with `package.json` (`@teaching/volleyball-site`, `semio.app.port.dev` new 60xx, env `TEACHING_VOLLEYBALL_PORT`), `📋️project.json`, `📜️script.ts`, `tsconfig.json`, `tsconfig.site.json`, plus `🌐️.html`, `🟦️.ts`, `🎨️.css`, `🛟️recovery/`, `🏗️builder/🌐️vite/🟦️.ts`, `🧪️tests/🎚️config/🟦️.ts`.
2. Set `VOLLEYBALL_SITE_HOST = "volleyball.semio-tech.com"` in the builder, the host spec and the release manifest name. Add a test asserting it, like `🧪️tests/📄️host-document`.
3. Add the new packages to `🎓️teaching/package.json` `workspaces` and run the package install through `repo` (regenerates `🎓️teaching/bun.lock`). Do not hand-edit the lock.
4. Add `📋️build-owners.json` entries for each new project (same format as above).
5. Add the `.claude/launch.json` entries (`volleyball-site`, `volleyball-site-native`, `volleyball-site-release`) on a free port.
6. Reuse the shared chain: `@semio-tech/ui-styling` for `🎨️.css`, `@semio-tech/ui-react/chrome` for shell and surface, and a local `🌐️i18n` with `english` and `german` bundles.
7. For a 5-1 rotation simulation, add the app module under `🎯️targets/⚛️react/...` exactly as the staffage target does (`📚️app/🟦️.tsx`), keeping the builder's `staffageModelPipeline`-style treeshake only if 3D exporters are used.
8. Deployment: no workflow exists for staffage or play in this checkout. Copy `.github/workflows/architecture-course.yml` (GitHub Pages, custom domain set in repo settings, `CNAME` ignored with the Actions source) if volleyball should publish from GitHub, or follow the staffage pattern (CNAME and `.nojekyll` written into `dist/release`, served behind a CDN).
9. Keep English as first and German second. No default language. Keep all test cases under `🧪️tests/<case>/🟦️.ts`, with `🥒️.feature` specs for language-agnostic behaviour.

## Caveats

- Paths with emoji are as the file system shows them (variation selectors included).
- I did not verify the dist/release deployment path for staffage beyond the ticket `STAFFAGE-WEBSITE-CDN-REDEPLOY-READINESS` referenced in `launch.json`.
- No file except this report was edited or written.
