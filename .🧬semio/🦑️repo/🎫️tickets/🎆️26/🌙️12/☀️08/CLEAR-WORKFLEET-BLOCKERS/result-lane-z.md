# Lane Z: tooling-compiler refusal on g1-m03

## Findings
- (a) Resolution is not parser-only. `🔷️typescript-compiler/🟨️.mjs` checks two candidates declared in its schema (`candidates: ["parser","root"]`): `📦️parsers/node_modules/typescript`, then `<root>/node_modules/typescript`. Under bun workspaces typescript is hoisted to the root, so the empty parser slot (`📦️parsers/node_modules` is an empty dir/symlink by design) is normal. The refusal text, however, printed only the first slot (`rows[0]`), which made the declared location look wrong. No regression in the resolution logic (last change 2026-12-04).
- (b) `📦️parsers/package.json` declares `typescript: 5.9.3` (devDependencies) and the package is in the root workspaces list and `bun.lock`; the declaration is complete. The record is `typescript-compiler-absent` with `retry: never`, seen at 07:05Z in `service-failure-5dc257a8.txt` (g1-m03) and `service-failure-cec13701.txt` (g1-m18): the graph inference ran while the machine's root `node_modules` was absent, i.e. during the dependency generation swap / before the dependencies stage finished. The readiness stage already handles this: after a clean dependencies exit, `compiler()` (readiness `🟦️.ts` line ~1825) re-inspects, discards the dependency receipts and retries (`tooling-compiler`, with back-off). It is self-healing, no manual install needed.
- (c) Other workers pass because their root `node_modules/typescript` was in place when the inference ran. Current evidence: ready.json of g1-m03 has `refusal: null`, stage repo-mcp (2/5), state running, attempt 6; no `tooling-compiler` anywhere in the live records. Here, `inspectTypescriptCompilerV1` returns ok 5.9.3 via the root slot.
- The repo-mcp stage of g1-m03 failed earlier (16:14Z) on a busy fixed image (`.cache/b/r/fixed.dmg` attached at `-`), and at 17:28Z on a `diskutil` ETIMEDOUT: other lanes (disk/image), unrelated to the compiler.

## Fix
Misleading diagnostic only (schema first, then code, then test): the `typescript-compiler-absent` text now names every slot that was tried (`none of {tried} exists`), in English and German.
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚀️bootstrap/🔷️typescript-compiler/🧬️schema/🔣️.json`
- `.../🔷️typescript-compiler/🟨️.mjs` (`{tried}` placeholder expands to the candidate paths)
- `.../🔷️typescript-compiler/🧪️tests/🟦️.ts` (absent refusal asserts both paths in en/de)

## Verification
- Manual node check on a tree with the real manifest and no install: message lists both `📦️parsers/node_modules/typescript` and `<root>/node_modules/typescript`.
- Live tree check: `inspectTypescriptCompilerV1({root})` -> ok, 5.9.3.
- `repo test-file` on the compiler test was started in the foreground; with fleet load ~69 it exceeded the tool timeout (see below). `repo dependencies sync` not run: the root install is current and the machine is saturated.

## Verification (coordinator)
- `repo test-file` on `🔷️typescript-compiler/🧪️tests/🟦️.ts`: 9 passed, 0 failed (lane Z final report).
