# Preparation input escapes its repository (snapshot lane)

Root cause: the opposite of the first guess. The controller runs the recipe with cwd and `SEMIO_WORKSPACE_ROOT` = the lane snapshot (`~/.l/3f08/s/repo-4`), and the custody observer (strict, unchanged) admits only that root. The Stdio preparation script (and three siblings) read `this.originalRoot` (the live checkout), so every input lay outside the observer root. Evidence: a temporary message showed `root=repo-4`, `path=/Users/ueli/Documents/semio/...` (removed).

Fix: a preparation reads the checkout its issuer names (`SEMIO_WORKSPACE_ROOT`), accepted only if it is the caller's root or original; a foreign root is refused (`Actual Cargo preparation workspace required`); nothing named keeps the original checkout.
- `🧰️framework/🔨️modules/🏃️process/🧭️routing/🟦️.ts`: `preparationWorkspaceRootV1`, `Script.preparationRoot`, `Script.preparationCheckoutPath`.
- Scripts switched from `originalRoot`/`originalCheckoutPath`: Stdio prepare script, remodeling script, graph manifest `GenerateScript`, entity-kinds `GenerateScript`.
- Tests: `🧭️routing/🧪️tests/🟦️.ts` (law updated; new fixture test with python3 oracle), fixture `🧫️fixtures/🧪️preparation-workspace.json`. Direct bun run: 2 pass.

Verification: the `repo cargo ... test -p semio-hub-stdio-pdf --test committed_descriptor` command passed owner preparation, compiled 774 units and ran the test: it FAILS on a real descriptor diff (committed `commitCheckpoint` vs described `switchAlternative` for actions[2], useWhen texts etc.). Log: `🗑️generated/direct/descriptor-test3.log`.
