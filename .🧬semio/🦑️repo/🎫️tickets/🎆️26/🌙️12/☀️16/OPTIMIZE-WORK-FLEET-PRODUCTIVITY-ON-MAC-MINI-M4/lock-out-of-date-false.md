# Worker "lock file out of date" (axe-core, stylelint): replica staleness, not a false check

## Verdict
The check is correct and compares like with like. The workers really read a stale root `package.json`: the replica's winning version of it is the old 21999-byte file (sha 7d45eaae...) without `axe-core` and `stylelint`, while `bun.lock` (sha 4ea949de..., 12:36 today) is new. The hypothesis of a role- or scope-projected manifest dropping the packages is refuted.

## Emitting code
- Text: `lock-sync/🧬️schema/🔣️.json` (`stale-in-lock`: "{member} no longer declares {section} {dependency}, which the lock still lists"; member `""` renders as "scope root").
- Path: `storage/🟦️.ts` `produce()` calls `requireStagedJavascriptLocksInSyncV1(fresh.map(...))` before admission, then `checkStagedJavascriptLockV1` in `lock-sync/🟦️.ts`. Stack in `ready-log-dependencies*.txt` confirms `requireStagedJavascriptLocksInSyncV1`.
- Inputs compared: the staged `package.json` (the real root manifest minus `inertManifestFields` and `scripts`/`semio`, workspaces renamed `w/<i>`; `devDependencies` are kept) and `manager.projectLock(real bun.lock)`. Nothing is dropped per role or scope.

## Reproduction on g1-server
- `javascriptStaleLockTextsV1(root)` on this tree: `[]`.
- Staged projection built by hand from this tree (script `repro-staged.ts`): no `stale-in-lock` finding (only non-frozen patchedDependencies rows, because the script maps no patches).
- So with this tree's `package.json` the check passes. The failing workers must have had a different `package.json`.

## Evidence of replica staleness (`/Users/Shared/semio-store/v1`)
Puts of `package.json` across all origins' segments, by HLC:
- 12-18 06:14:31 g1-m03 put 6b19dbd3 (22052 B, has axe-core and stylelint; this is the file on g1-server, mtime 12-18 06:15).
- 12-18 17:20:39 g1-m04 put 7d45eaae (21999 B, no axe-core or stylelint), `base: null`, HLC `1797610839278-000087-g1-m04`. This is later than m03's, so last-writer-wins makes it the head.
- Every snapshot since (g1-m04 `.../1797659973798-g1-m10`, `...678050676-g1-server`, `...682360586-g1-m10`, `...684374590-g1-m04`) lists `package.json` = 7d45eaae with that HLC, and `bun.lock` = 4ea949de (new) from 12:36:59 today.
- Blob check: 7d45eaae and 2f200203 contain 0 hits for `"axe-core"`/`"stylelint"`; 6b19dbd3 contains both.
- Lock has them as root `""` devDependencies (bun.lock lines 98 and 220), hence "scope root".
- Failure records: g1-m16 (13:07Z), g1-m10 (12:56Z), g1-m13 (~12:37Z, recovered 12:53Z). g1-m13 recovered after a later rebaseline/convergence changed the file it read.

Lagging file: root `package.json` (g1-server tree = 6b19dbd3, replica head = 7d45eaae). `bun.lock` did not lag. g1-server's disk and its own snapshot manifests disagree, so the server never published its newer content over m04's blind put (`base: null`, a rebaselined worker re-asserting an old file).

## Remedy (not applied: shared `package.json`, last-writer-wins)
Republish the correct `package.json` from g1-server with a fresh HLC (any real content write that the replica daemon ingests, then verify `heads`/snapshot show sha 6b19dbd3 or newer). Until then every rebaselining worker converges to the stale manifest and fails `dependencies`.

## Code and tests
- No behaviour change: nothing falsely blocks; refusing is right because Bun would refuse the frozen install.
- Added corpus cases to `lock-sync/🧪️tests/🔣️.json` (language-agnostic, checked by Ajv and the independent Python oracle `🐍️.py`):
  - staged: a stale root manifest without the two devDependencies yields exactly two frozen `stale-in-lock` rows;
  - staged: the manifest declaring them yields no finding (like-with-like);
  - texts: the exact observed worker message (EN).
- Run: `bun test --timeout 120000 ./🧰️framework/.../🔒️lock-sync/🧪️tests/🟦️.ts` gives 29 pass, 0 fail.
- Ticket scripts: `repro-lock-out-of-date.ts`, `repro-staged.ts`.
