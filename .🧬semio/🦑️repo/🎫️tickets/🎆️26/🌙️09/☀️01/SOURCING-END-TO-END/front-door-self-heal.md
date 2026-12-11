# Front Door Self-Heal, December 8, 2026

Follow-up of [dependency-store-recovery-2026-12-08.md](dependency-store-recovery-2026-12-08.md): `repo dependencies ensure` must start with no installed package at all.

## Finding: the failing edge was lazy, the capture treated it as eager

The recovery note blamed the front door's static closure. Measured, it is not: the eager closure (static imports and requires, from source text, no installed package needed) of every module the launcher runs before and while `dependencies ensure` works already contains no installed-package import.

| Entry | Eager files | Installed imports |
| --- | ---: | ---: |
| door script `🏗️build/🚪️door/📜️script.ts` | 1 | 0 |
| door main, machine state, run-record tee, snapshot origin, status | 2 to 109 each | 0 |
| sealed trampoline | 860 | 0 |
| sealed door entry | 188 | 0 |
| dependencies kernel `⌨️command/📦️dependencies` | 1,388 | 0 |
| dependency bootstrap `⚡️caching/🚀️bootstrap/📦️dependencies` | 1,040 and 1,835 (script) | 0 |

What failed was the promotion capture. It follows literal `import()` edges and declared runtime-data companions as well, and it resolves every bare specifier of every captured file against `node_modules`, so one lazily loaded module with `import ts from "typescript"` (`💻️os/🔌️plugin/🌐️browser-bundle/🏗️materialization/🧬️jco-module-rewrites`, reached from the dependencies kernel only through `🏪️store/📦️packaging/🔌️provider`, a declared companion) aborted the capture of the whole implementation. The sealed loader then verified all installed marks eagerly and threw `SEMIO_INSTALLED_DRIFT` (`typescript@5.9.3 -> unreadable`).

Closure of the capture, before (real capture, store present, `installed:true`):

| Entry | Files | Installed packages (import sites) |
| --- | ---: | --- |
| sealed door entry | 3,630 | `@iarna/toml` (3), `typescript` (6), `esbuild` (1), `yargs` (1), `nx` (3), `next` (1), `vite` (2), `storybook` (1), `vitest` (1) |
| dependencies kernel | 3,582 | the same without `storybook` and `vitest` |

All of these sites are reached lazily (a literal `import()` or a computed-site companion). Each one used to be fatal when its package was missing.

## After

- Eager closure: unchanged at zero installed imports, now guarded by a test.
- Capture without any installed package (fixture copy of the 3.6 k captured files, only workspace links in `node_modules`): succeeds for the sealed door entry and the dependencies kernel; every lazily imported installed package is admitted as `installed:<name>@absent`.
- Sealed loader with a lost or changed store: loads, and refuses an absent or unreadable package only when a module that imports it is actually loaded.

## Changes

- `⚡️caching/🚀️bootstrap/🛠️tools/🔏️authorizers/🟦️.ts`: the walk records the import edges of every file (literal `import()` and declared or discovered runtime-data companions are lazy edges). A missing package (nothing found, dangling link, or a hit outside the checkout such as Bun's global cache) is no longer fatal at once: after the walk, a miss whose importer is not reachable over eager edges from the entry is admitted as an `absent` mark and recorded as a `package` observation with no candidate (the memo then proves the absence and recaptures as soon as the package appears); a miss of an eagerly reachable importer still refuses with its importer chain.
- `⚡️caching/🚀️bootstrap/🛠️tools/🔏️authorizers/🧭️sites/🧬️schema/🔣️.json` and `🟦️.ts`: schema-first constant `absentVersion` (`absent`), exported as `closureAbsentVersionV1`.
- `🏗️build/📥️source/🔏️closure/🍞️bun/🟦️.ts` (sealed loader): the load-time verification of installed marks skips `@absent` marks and an unreadable package (marked `unreadable` on the drift error); a changed version still fails fast, and every use of a missing, absent or drifted package is refused when its importer module is loaded, with the existing `installed-drift` text in both languages.
- `🏗️build/🏛️sealed/🌱️eager-closure/🟦️.ts` (new): walks the eager (or, with `lazy`, the capture) closure from source text only, no installed package needed, workspace members resolved through the captured publication; reports every installed-package import with its importer chain.
- `🏗️build/🏛️sealed/🧪️tests/🌱️self-heal/🟦️.ts` and `🔣️.json` (new): the guard.
- Scripts kept for the audit: `self-heal-closure-walk.ts`, `self-heal-installed-census.ts` in this folder.

## Tests

`repo test-file 🧰️framework/…/🏗️build/🏛️sealed/🧪️tests/🌱️self-heal/🟦️.ts`, 16 tests, all pass:

- 11 language-agnostic closure cases from `🔣️.json` (static, dynamic, lazy file with a static import, eager chain, workspace member, scoped subpath, builtins, type-only imports, require, re-export, mix). Each asserts the eager and the lazy installed packages and compares our import sites with an oracle built on TypeScript's own parser (`ts.createSourceFile`, import declarations, export declarations, `import = require`, `require()` and `import()` calls, type-only elision).
- The same oracle over every module of the lazy front-door closure (about 3,000 files): zero differences.
- The guard: the eager closure of all 13 front-door entries has zero installed-package imports, so the regression cannot return.
- Capture cases: a lazy miss is admitted as `absent`; an eager miss still refuses with its importer chain.
- The fixture capture of the sealed door entry and the dependencies kernel without any installed package (a private temporary directory, only workspace links, removed afterwards).

`repo typecheck` of the eager-closure module and the guard passes with 0 errors. Typechecking the authorizers, sites and loader files together with their 70 importers shows no error in the lines changed here; the remaining errors (`bun/🟦️.ts` line 52, `🚚️launch/🧪️tests`, `📖️lazy-reader`, `manifest-gate`, `workspace-cut`) were already there and belong to concurrent edits.

Neighbouring suites run: `🧭️sites`, `🕸️resolution` and `🧊️memo` pass. `🧭️closure-law` fails 2 tests because `🩺️doctor/🔌️ports/🟦️.ts` is no longer imported by any command closure (a concurrent doctor edit, unrelated). `📥️stream` fails 3 tests whose fixtures capture an entry under `.cache/test-sandbox` outside the replica root (`Closed authorizer relative source path required`, raised in the live read before any code changed here) and a snapshot-changed loader probe; I did not establish a baseline for them.

## Not done

- Re-promotion after the store is restored: a snapshot promoted while packages were absent refuses those lazy imports with `installed-drift` (`typescript@absent -> 5.9.3`) until the next promotion; `repo dependencies ensure` itself never needs them. The memo proves the absence, so the next promotion recaptures at once.
- The ensure ownership walk cost (1.8 M `readText` steps) and the launcher replacement gap from the recovery note are separate work.
