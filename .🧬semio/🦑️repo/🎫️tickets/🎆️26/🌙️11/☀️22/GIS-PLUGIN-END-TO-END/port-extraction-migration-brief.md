# Migration brief: old extracted-function helper to the port-extraction engine

Engine (new, final): `🧰️framework/🔨️modules/🏃️process/🧪️testing/🔌️port-extraction/🟦️.ts` (read its source and `🧪️tests/🟦️.ts` first). Public entry shim: `🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🔌️port-extraction/🟦️.ts` and package specifier `@semio-tech/process/testing/port-extraction`.

Old helper (being deleted at the end, do not edit it): `🧰️framework/🔨️modules/🏃️process/🧪️testing/🧩️extracted-function/🟦️.ts`.

## Import rewrite

Keep the same import style the file uses and only change the path segment `🧩️extracted-function` to `🔌️port-extraction` (relative forms) or `testing/extracted-function` to `testing/port-extraction` (package form). Import only the new names.

## API mapping

| Old | New |
|---|---|
| `await loadProductFunctionsV1(url, ["a","b"], ports)` | `await extractPortedFunctionsV1({module:url, names:["a","b"], ports})` (record of functions) |
| single name | `await extractPortedFunctionV1({module:url, name:"a", ports})` (the function itself) |
| `loadProductFunctionsSyncV1(url, names, ports)` | `extractPortedFunctionsSyncV1({module, names, ports})` / `extractPortedFunctionSyncV1({module, name, ports})` |
| `evaluateGeneratedSourceV1(text, "Name", ports)` | `extractPortedFunctionSyncV1({module: <any real path or URL as anchor, e.g. import.meta.url's file>, name:"Name", source:text, ports})`; the binding may be a function, class, const or enum |
| `productClosureCodeV1(url, names, portNames)` + `evaluateExtractedFunctionV1(code, name, ports)` | one `extractPortedFunction(s)(Sync)V1({module:url, name(s), ports})` call; drop the closure text |
| `evaluateExtractedFunctionV1(literalText, name, ports)` | `extractPortedFunction(Sync)V1({module:<anchor>, name, source:literalText, ports})` |

`module` is a URL, an absolute path or a `file:` URL string. `source` replaces the text read, `module` still anchors relative imports, `import.meta` and bare resolution.

## Strictness (the point of the migration)

- Every free identifier is bound from the module itself (real imports, copied top-level helpers, globals). Pass in `ports` ONLY identifiers the test deliberately fakes.
- A port the function does not use is refused (`port-extraction.port.unused`, lists every idle port): delete stale ports. An identifier that resolves to nothing is refused (`identifier.unresolved`): the old helper tolerated it via a pass-through stub; supply a real fake port for it if the function really uses it, or fix the test.
- `shared` is a bag of fakes reused by several extractions in one file: only the names the function uses are bound, the rest are ignored. Use it only where one file reuses one bag for several extractions that each use a subset; everywhere else use `ports`.
- A port may not be named like the extracted function itself.
- No comments inside definitions; docstrings start with an emoji; be concise.
- Do not weaken a test (keep every test, name, assertion). Do not hide a failure.

## Verification (mandatory per file)

Baselines were recorded before any change. Run from any directory:

`/private/tmp/claude-501/s/132346624487/scratchpad/ope/cmp.sh "<repo-relative path of the test file>"`

It prints baseline pass/fail, after pass/fail and any NEWLY FAILING test names. Required: no newly failing test, pass count not lower than baseline, fail count not higher. A test failing in the baseline for a product reason stays as is (do not fix product drift); a test that fails now only because of strictness (unused or unresolved port) is a test defect: fix it. For a helper file that is not itself a test (fixture, `signals.ts`), run the test file(s) that import it.

## Rules

- Repo `/Users/ueli/Documents/semio` is one shared live worktree; re-read a file right before editing it; NO git commands that modify anything; no cargo; no `repo dashboard`.
- Edit only your assigned files (plus a fixture they import if necessary). Put any scratch under the scratchpad directory, not in the repo.
- If a use cannot be expressed through the engine (statement slice, nested closure), restructure the test to wrap the text into a named function and pass it as `source`; as the very last resort use a plain `new Function` for that site and report the site. Never leave a use of the old helper.
- Final report (short): per file `base pass/fail -> after pass/fail`, ports deleted as stale, residual `new Function` sites, anything surprising.
