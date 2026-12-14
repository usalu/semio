# 🔎️ Retained Cargo source checkout required (2026-12-13)

## Symptom
`repo run semio-hub-note-component:component:prototype` (run 20261213T165033463Z-40988) and
`repo run semio-hub-gis-component:component:prototype` (run 20261213T171008973Z-62126) fail in
`@semio-tech/os-plugin-native-transpile-rs:build:prototype` and `@semio-tech/os-plugin-describe-rs:build:prototype`
with `Retained Cargo source checkout required`
(`repositoryCargoSnapshotEnvironmentV1`, `native-build/🟦️.ts:72`).

## Root cause
The checkout-snapshot module (`checkoutSnapshotOfV1`, `<base>/c/<id>`) is NOT broken, and no lane marker/receipt is stale
or missing. The error is the correct last line of a source-authority chain that fell through:

1. `NativeTranspileBuildScript.run` passes `this.implementationRoot` as `sourceRoot` (pinned by a test).
   `repositoryCargoSourceEnvironmentV1` accepts that source only if it is (a) the workspace, (b) the caller's own
   issued checkout, or (c) the snapshot lane the running process is bound to (`snapshotLaneRootOfV1(process.env)`).
   Anything else must be a retained `c/<id>` checkout, which a lane is not.
2. In the failing runs the script was loaded from `/Users/ueli/.lv/o/3f08/s/repo-2/...` (see stack), but the run's own
   environment names another lane: the gis run recorded digest `sha256:39c4b67113ae`, which is exactly
   `~/.lv/o/3f08/s/repo.receipt.json` (lane `repo`), while the code ran from lane `repo-2`.
3. The absolute script path inside `... native owner-command ... -- repo "<abs>/📜️script.ts" build` is baked into the
   Nx target declaration when the graph is inferred (`native-producer/native.rs::bind` expands against the workspace
   the graph worker read, i.e. the cut folder). The resident graph host (`repo service host run`, pid 45177, started
   17:52 by another run, lane `repo-2`, still alive) served that plan to later runs of other lanes, so every
   declaration carries lane `repo-2` paths.
4. `callerSourceCommandArgumentsV1` only rebased paths of the caller's ORIGINAL checkout onto the caller's root; a path
   of a foreign lane was left alone. The child therefore ran code from a lane that is neither the live tree, nor the
   caller's lane, nor a retained checkout, and the source check refused it. Earlier runs (c18, 14:30-16:30) baked live
   paths (no `.lv/o` in their logs) or ran from their own lane, so they reached rustc.

Side facts: lane `repo-2` is held by pid 43885 (stdio run), its receipt was rewritten 17:52 (digest f09843863b7c, mode
digest); lane `repo` receipt 18:10 (digest 39c4b67113ae). Neither lane needs repair or removal: removing `repo-2` would
break the live stdio run.

## Fix
`laneHeldPathV1(original,path)` (new, `frozen-origin/🟦️.ts`): a path below a source snapshot lane of `original`
(sibling `<lane>.receipt.json` names that folder and `original` as live root, any mode) maps to the same path of
`original`. `callerSourceCommandArgumentsV1` applies it before `callerSourcePathV1`, so the declared script runs
- on the live tree for a digest-mode caller (source === workspace, no proof needed, as in c18),
- in the caller's own lane for a root-mode caller (idempotent for its own lane),
and a lane of another checkout, other programs and foreign paths stay untouched.

Files changed (backups in `🗑️generated/flight67-backup/retained-checkout/`):
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/📦️artifacts/📋️native-orchestration/📥️invocation/🟦️.ts`
- `.../📥️invocation/🧊️frozen-origin/🟦️.ts`
- `.../📥️invocation/🧪️tests/🏠️source-path/🟦️.ts` (new test: foreign/own/other-checkout lanes, digest and root callers)

## Tests
- `📥️invocation/🧪️tests/🏠️source-path/🟦️.ts`: 5 pass (incl. the new one)
- `📥️invocation/🧊️frozen-origin/🧪️tests/🟦️.ts`: 6 pass
- `native-build/🧪️tests/🧊️caller-source/🟦️.ts`: 5 pass
- `📥️invocation/🧪️tests/🏠️caller-root/🟦️.ts`: 4 pass, 1 FAIL, unrelated and pre-existing (expects message "Original" for a
  service without generation; gets `invalid caching.artifacts.original-nx-daemon-service-capabilities-required`; code
  path untouched by this change).
No build was run.

## Promotion
Needed for the fix to take effect: `callerSourceCommandArgumentsV1` runs in the `native owner-command` process, which
loads the sealed implementation, not the live tree. Not run (instructed). The next `repo` command will see the drift and
start a background promotion while it runs the previous snapshot, so either promote explicitly or run twice.
Independently, stop or let expire the stale resident host 45177 (lane repo-2) / 50203 (lane repo, 4 h old) so new
plans are not served with foreign-lane paths; the fix makes such plans harmless but does not remove the mixing.
