# Provider Link Confinement Failure (2026-12-06)

## Cause
The failing condition is the first one: `allowed(path)` is false (not length, hop limit or cycle; the paths are about 96 characters).

The 22:35 Dec 5 change (`javascriptDependencyContentKeyV1`) removed the checkout root from the generation key. The six generations built at 22:54 Dec 5 under `.cache/b/d/m/j/` (play is `22217e90...`) are therefore shared by every checkout. Their `node_modules/@semio-tech/*` links are absolute links into the checkout that built them, here `/Users/ueli/Documents/semio/<source>`.

The snapshot lane (`~/.l/3f08/s/source-bf30dda1`) reads those links. The target is neither a selected generation stage nor one of the snapshot's own source paths, and it lies outside the store root, so `allowed()` refuses it. `relocate()` only mapped former store roots. The Dec 4 generations linked into the snapshot, which is why the release passed at 21:28 Dec 5.

Reproduced with `🗑️generated/walk.ts`, which follows the 25 declared Play dependencies through generation `22217e90`.

## Fix
`💾️storage/🟦️.ts`, `readJavascriptDependencySourceOwnerCandidatesV1`:
- `relocate` now rebases a link that names another checkout onto this checkout's own Source member. The path must end in `/<source.path>` or `/<source.path>/package.json`, lie outside the store root, and the longest source wins. A path naming no Source member stays unrebased and is still refused.
- The refusal now names the failed condition and the path: `Confined bounded declared provider link required (unconfined|overlong|hops|cycle, hop N): "<path sliced to 256>"`.

A generation holds only checkout-neutral content, and every consumer verifies its providers against its own Source tree.

No regeneration is needed: the existing 22:54 generations are accepted as they are.

Not done: the shared generation's absolute workspace links still name the producing checkout, so at runtime a snapshot lane resolves workspace packages to that tree. Neutral links cannot be written by the producer, because the neutral root is virtual and never created, and bun writes the links itself. Making runtime resolution per consumer needs a binding-level link layer (a later design step).

## Tests
- `🧪️tests/👓️reading/🔣️.json` gains `foreignCheckoutCases` (rebased accepted, unknown-source refused), driven by the new test `neutral dependency Source owner declared execution rebases foreign checkout provider links` in `🧪️tests/👓️reading/🟦️.ts`.
- The existing provider-instance test now asserts the diagnostic message and passes `sep` to its extracted-function harness (`relocate` already used `sep`).
- The "projects exact Source generation" oracle now uses the path-independent content key (`"."` and workspace-relative material paths). It was stale and its failure closed process admission for every later test in the file.
- Each of the two tests passes when run alone. The whole file could not be run cleanly: other sessions' in-flight edits broke it (postorder retirement test failure cascading, `memoizedPhysicalFilesV1` export missing at times).
