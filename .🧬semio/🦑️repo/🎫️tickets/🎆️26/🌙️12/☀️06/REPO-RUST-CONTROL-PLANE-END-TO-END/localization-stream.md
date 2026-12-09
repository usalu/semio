# Localization stream: language-catalogs law

Goal: make the `language-catalogs` law pass by fixing the code, not by raising allowances.
Law: `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚖️laws/🗣️language-catalogs/` (TS law, `🔒️allowlist/🔣️.json`, corpus test with an independent Python checker).

## Result

| Rule | Before | After |
| --- | --- | --- |
| `prose-literal` (English literals as first argument of `Error(`, `console.*(`, `stdout\|stderr.write(`) | 596 findings, about 2810 literals in about 600 files | 0 (`localization-scan.mjs` prints `{}`) |
| `default-language` | 40 | 0 |
| `allowance-stale` | 53 | 0 |
| allowlist `ceiling` | 9569 | 9267 (file count 877 to 875) |
| allowlist `defaultsCeiling` | 10 | 7 |

The law corpus test (`🧪️tests/🗣️corpus/🟦️.ts`) passes under the repo-managed bun: 6 pass, 0 fail, 129 expect calls. The allowlist only went down (`localization-ratchet.mjs` aborts when any count would grow).

## Approach

1. Scan (`localization-scan.mjs`, `localization-sites.mjs`, `localization-lex.mjs`) lists every offending site with a JS lexer, so literals in strings, templates and regexes are never confused.
2. Codemod (`localization-codemod.mjs extract|apply|dups`) groups sites by owning module, appends keys to the module's catalog `📖️texts/🔣️.json` (`{version,id,languages:["en","de"],messages:{key:{en,de}}}`, identical `{placeholders}` in both languages) and rewrites the site to `refuseXxxV1(code, "key", {values})` or `sayXxxV1(...)`. Modules without a catalog get a generated `📖️texts/🔣️.json` and `🟦️.ts` (`bindCatalogV1`).
3. German is a hand-made dictionary (`localization-translations.json`, extended by `localization-translations-extra.mjs`, checked by `localization-validate-tr.mjs`).
4. Duplicate imports and local wrappers that clash with new imports are fixed by `localization-dupimports.mjs` and `localization-localdecl.mjs`.
5. Default language: no code path assumes a language any more. `?? "en"`, `|| "en"`, `languages[0]`, `?"de":"en"` and `SEMIO_DASHBOARD_LOCALE` fallbacks became explicit resolution through `resolveLanguageV1(...)` / `chooseLanguageV1(...)` or the explicit `"both"` of disk code (`localization-defaults.py`, `localization-defaults-context.mjs`).
6. Tests that asserted English text now assert the stable catalog key slug (`localization-tests.mjs`, `localization-testfix.mjs`). Hosts that evaluate extracted function text in isolation (closure tests) receive `refuseCachingV1` through `Object.assign(globalThis, ...)`.
7. Ratchet (`localization-ratchet.mjs`) regenerates the allowlist from the sources.

Byte-captured modules (`runtimeSourceUrlV1`) cannot take relative imports and `.cjs` cannot import `.ts`: those keep kebab-case identifiers as the message (not prose), e.g. `📥️inputs/📋️data/🟨️.mjs`, the `🗂️workspaces/🟦️bun/🟨️.cjs` and `🧪️testing/🌐️browser/🩺️executables/🟨️.cjs` helpers, and the embedded bun closure program.

## Behavior notes

- A refusal now carries `code catalogId.key {json}` as `Error.message` and renders in the caller's language through the catalog. Code that previously fell back to English when no language was given now refuses to choose (no default language), or renders both languages on disk paths.
- Comparisons against old English messages (`📄️retirement-file`, `🧹️cache-gc/⌨️command`, `💾️owner-checkpoint`, `📸️vite-cut`, `🔏️authorizers`) were changed to keys.
- Rust was not touched, so no `cargo check` was needed.

## Scripts (kept in this folder)

`localization-scan.mjs`, `localization-scan.ts`, `localization-sites.mjs`, `localization-lex.mjs`, `localization-codemod.mjs`, `localization-translations.json`, `localization-translations-extra.mjs`, `localization-validate-tr.mjs`, `localization-addkeys.mjs`, `localization-defaults.py`, `localization-defaults-context.mjs`, `localization-embedded.mjs`, `localization-captured.mjs`, `localization-consumers.mjs`, `localization-dupimports.mjs`, `localization-localdecl.mjs`, `localization-ratchet.mjs`, `localization-tests.mjs`, `localization-testfix.mjs`, `localization-runtests.sh`, `localization-typecheck.sh`.

## Changed files

The full list (947 paths: about 600 sources, 49 catalogs with their generated `🟦️.ts`, 262 tests, the allowlist) is in `localization-changed-files.txt` in this folder. Hand-edited beyond the codemod: `🏃️process/🏗️build/🌡️host-capacity/🛡️warden/⌨️main`, `🏗️build/🌐️remote-cache/📊️status`, `🏗️build/🌐️remote-execution/📊️status`, `⚡️caching/🚀️bootstrap/🛰️fleet-fetch/📦️install`, `🕸️dependencies/⚖️truth`, the two `.cjs` helpers, `🏗️build/🔏️closure/🍞️bun`, and the closure tests (`🧾️closures/🧪️tests/*`, `🗂️members/🧪️tests`) which now provide `refuseCachingV1`. The dependencies catalog gained `sayDependencyV1`.

## Verification and open risks

- Law corpus test: green (bun direct). `repo test-file` and `repo typecheck` are slow here (capacity waits, edit-health blocking and an unrelated vitest-config capture refusal), so tests were run directly with the repo-managed bun.
- Consumer tests: the 262 test files of the changed list were run with bun. Failures that came from this stream (stale English asserts, extracted-function harnesses lacking `refuseXxxV1`, missing imports in `💰️funding`, `🛂️readmission`, `🧩️closure-kinds`, `🗂️suites`) were fixed and rerun green. `localization-missing-imports.mjs` now reports 0 unresolved `refuse/say` helpers.
- Remaining failures are environmental or from other agents work: missing parent Script process invocation, `hdiutil`/rustup not available, host free space, in-progress `CargoPreparationExclusiveV1`/`sameClosureReadDescriptorV1`/`repositoryCacheStorePartitionRootV1` renames, `growth-worker` stderr relay, the `generated-owner` Remedy suffix, and the `🧾️closures/🧪️tests/🪟️window` harness.
- Coordinator recipe correction (`CARGO_BUILD_BUILD_DIR=.../t2/b`) noted; no cargo command was run because no Rust file changed.
- Tests that need `SEMIO_TEST_ARTIFACT_DIR` were run with a scratch directory.
- `🧾️closures/🧪️tests/🪟️window`: failures come from another agent's in-progress rename (`retireOptionalGroupsHeadroomV1` is in the working tree only), not from this stream.
- The full TypeScript typecheck did not finish (host capacity); unverified there: say-helper level types and `"both"` acceptance in disk-recovery receivers.
