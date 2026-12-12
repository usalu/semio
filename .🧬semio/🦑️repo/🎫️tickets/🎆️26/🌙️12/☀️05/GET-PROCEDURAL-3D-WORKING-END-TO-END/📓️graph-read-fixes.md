# Graph read fixes

B = `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build`

## Fix 1: snapshot used set no longer imports the test-file Vitest loader
- `B/📸️snapshot/🧊️frozen/📋️used/🟦️.ts`: dropped the imports of `🔬️test-file` and its Vitest loader. New type `SnapshotVitestSourcesV1`; `snapshotScopeOfOperationV1` and `snapshotUsedOfOperationV1` take an optional `vitest` port that yields each declaring project's project file and configs; the config import closure is still collected here.
- New `B/🔬️test-file/🧪️vitest/📸️used/🟦️.ts` (`testFileVitestSourcesV1`), the only place that joins the two.
- `B/📸️snapshot/🚪️door/🟦️.ts` passes the port (scope and capture ports). `B/📸️snapshot/⏩️advance/🟦️.ts` type gains `vitest?`; `B/📸️snapshot/🟦️.ts` hands `ports.vitest` to the in-run recomputation (the dynamic import of `used` stays).
- Test (in `📸️snapshot/🧊️frozen/📋️used/🧪️tests/🟦️.ts`): the static value-import closure of disk, disk-recovery/real, snapshot and used contains nothing under `🔬️test-file/🧪️vitest`. The existing Vitest-used test now passes the port. Result: 4 pass.
- Not changed: the strict Nx authorizer (`⚡️caching/🚀️bootstrap/🛠️tools/🔏️authorizers`) still refuses bare imports resolving into node_modules in a non-installed closure. Loosening it widens a trust boundary; the cause (a static dependency of the plan path on vitest) is removed instead.
- `repo test-file --dry-run` of the cad layering test: passes, Vitest config resolved.

## Fix 2: recycle cap per read
- `B/🏡️resident/🏗️composition/🌐️host/👷️slice-pool/🟨️.mjs`: pool-level `recycledReads` (per root, tool, graph policy, owner, snapshot; newest 64). A load starts at the read's used count, the worker environment carries it (so the worker also stops asking), and after `maximumRecycles` a `slice-recycle` is refused with code `slice-recycle-limit` and the bilingual text `resident.slice-recycle-limit-reached` (`B/📖️texts/🔣️.json`).
- Tests in `B/🏡️resident/🧪️tests/♻️recycle/🟦️.ts`: new per-read test, bounded test updated. 4 pass.

## Verification
- `repo typecheck` of the 7 changed ts files: passed (56 files; `ports` is in scope at the in-run recomputation of `📸️snapshot/🟦️.ts`; the 24 other errors are elsewhere).
- `repo test-file`: `🔬️test-file/🧪️tests` exit 0 (the "fails on purpose" fixtures are intended); `📸️snapshot/🧊️frozen/🧪️tests` 28 pass; `📸️snapshot/🧪️tests` 46 pass; `📸️snapshot/🧊️frozen/📋️used/🧪️tests` 4 pass; `🏡️resident/🧪️tests/♻️recycle` 4 pass.
- `🏡️resident/🧪️tests/🌐️host`: 41 pass, 1 fail ("a service started by a client does not inherit the client's capacity grant..."): `appendServiceExitRowV1` gets an undefined directory at `🏡️resident/🏗️composition/🌐️host/🟨️.mjs:163`. Not in my change (the exit-log lane); not touched.

## Host test fix
Root cause: the test passed a hand-built `runtime` (`{directory,log}`) to the spawn function; the real runtime from `hostEndpointsV1` also holds `tag` and `exits`, and the service's start row is written to `runtime.exits` (`🏡️resident/🏗️composition/🌐️host/🟨️.mjs:163`). The service code is correct; the test now passes the full shape (`🏡️resident/🧪️tests/🌐️host/🟦️.ts`). Result: `🏡️resident/🧪️tests/🌐️host` 42 pass, 0 fail.
