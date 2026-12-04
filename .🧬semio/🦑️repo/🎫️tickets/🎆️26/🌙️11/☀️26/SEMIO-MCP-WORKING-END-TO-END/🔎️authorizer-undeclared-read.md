# Authorizer Compiler Refused An Undeclared Physical Source Read

## Symptom
`repo run semio-hub-stdio-component:component:prototype` planned for 75 minutes, then `nx:authorizers failed (1)` with `StaleImplementationErrorV1: Undeclared compiler-captured physical Source read refused` for `🏗️build/🧬️schema/🪶️lean.json` (`sourceCount` 2996), raised while the generated `.semio-authorizer-compiler.mjs` initialised.

## Root cause
- The compiler program initialises `🏗️build/🕸️graph/🔐️authority/🟦️.ts`. Its initialiser captures every file of the roster `🔐️authority/📋️sources/🔣️.json` (`graphSelf` + `graphAdditional`) through `captureBoundedSourceRevisionV1`. Those reads are checked against the captured manifest.
- `🏗️build/🧬️schema/🪶️lean.json` is read through a path argument (`graphDeclarationV1("../🧬️schema/🪶️lean.json")`), so no import and no literal relative path names it. The only declaration of it is the roster entry added to `graphAdditional` (roster modified 22:12).
- The capture (`captureNxAuthorizerSourcesV1`, `authorizers/🟦️.ts`) follows imports, literal `./x.json` sites, sibling `🧬️schema` directories and the `RuntimeDataCompanions` table. A peer change added a roster step, but it ran only when `installed` was true. `captureNxAuthorizerPairV1` captures the compiler closure (`📜️script.ts`) with `installed` unset, so the roster companions were never added: authority present, `lean.json` absent. Measured before the fix: 3002 files, `lean.json` not in the closure.
- Two aggravating defects in the same step:
  1. The companion list came from the roster JSON imported into the capturing process, not from the captured bytes, so a roster edited while a long-lived process runs (as here, 22:12 during a 75 min run) declares a different closure than the bytes the compiler later holds.
  2. A memo (`🧊️memo`) treated the roster as inert `data` (shape `hash("data")`), so partial replay accepted a changed roster without re-deriving companions.

## Fix (`🔏️authorizers/🟦️.ts`)
- `nxAuthorizerGraphCompanionsV1(bytes)` derives authority and companions from the captured roster bytes (closed schema checks); `nxAuthorizerGraphRosterPathV1` is the only constant held.
- The roster step no longer depends on `installed`. Installed captures keep the data-only treatment; compiler captures follow the companions as ordinary modules (their own imports, JSON and discovery are followed) via a `drain` pass run once more after the roster is known.
- The import shape of the roster is the hash of its derived companions, so a roster edit with a new companion moves the shape and sends the memo to a full walk.
- Result: compiler closure is 3003 files (only `lean.json` was missing), 16 build schema files.

## Tests
`🔏️authorizers/🧪️tests/🧭️closure-law/🟦️.ts` gained two tests: roster companions derive from supplied bytes (edited roster, malformed roster refused) and an installed authority capture holds every declared companion, including `lean.json`. Both pass. Checks with Bun 1.4.2: memo run served `capture` then `memo`, roster shape is not the data hash, memo manifest holds `lean.json`; the existing `compiler-init` test (real compiler closure initialises in Node) passes; the real compiler program compiled in `runtime`/`program` mode now runs past its initialisers (stops only at `Original parent Script process invocation required`, as expected outside a parent envelope).

## Unrelated, pre-existing
`closure-law` test "the command closures contain no site the capture would refuse" fails on three undeclared computed sites (`🌐️remote-cache/🧠️memory`, `🌐️remote-execution/🛰️sidecar/🗄️cache`, `🔍️discovery/🕸️runtime/🔎️verification`); none is a roster file, not caused by this change. `🧪️tests/🟦️.ts` cases that need a Script process envelope fail outside `repo test`.

## Computed import sites
The closure-law test "the command closures contain no site the capture would refuse" failed on three undeclared computed sites. The law (`ComputedImportSites` table in the authorizer schema) accepts a computed site only if the table declares its exact count; a literal specifier needs no declaration. Each site was resolved by the form the law intends:
- `🌐️remote-cache/🧠️memory`: `import(specifier)` with `specifier="bun:jsc"` is now the literal `import("bun:jsc")` (scheme specifier, no capture needed). No table row.
- `🌐️remote-execution/🛰️sidecar/🗄️cache`: `import("bun:jsc" as string)` is now the literal `import("bun:jsc")`. No table row.
- `🔍️discovery/🕸️runtime/🔎️verification`: three `import(join(root, config.browser...))` sites load the WGPU browser producer and mount modules named by `🔍️discovery/🕸️runtime/🔣️.json`. They are config data, so they stay computed and are declared as one table row (count 3, roots empty). Replacing them with literal imports was tried and rejected: it pulls the renderer product graph into every command closure and the capture then refuses it (`@semio-tech/ui-styling/builder/vite/assets` is not a declared private package), and it inverts the library-to-product layering.
Result: `closure-law` 8 pass (58 s), memory module tests 11 pass; the sidecar cache module has no tests of its own.
Note: while the verification imports were temporarily literal, `bun test` died silently with SIGTERM (rc 143) in this one test several times, though the same code run as a plain script worked. After the revert and table row it passed; the cause of the kills was not found.
