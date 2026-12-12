# Result WSF (12/11): worker stage failures m02/m08 workspace and m14 native

## Root causes
1. m02/m08 `Concrete captured workspace path required: ".cache/b/d/m/j/<hash>/node_modules/vitest/dist/config.js"`: the tooling authorizer walk (`captureNxAuthorizerPairV1`, non-installed, no memo on workers; the server replays a memo) reached `🔬️test-file/🧪️vitest/🟦️.ts` (`await import("vitest/config")`) through host-capacity -> disk-recovery -> snapshot -> frozen/used. `vitest` resolves via the root `node_modules` symlink into the per-machine dependency image; the capture refuses any `node_modules` path. In the current tree `used` imports only `vitest/📍️declarations` (no external import), so `vitest/🟦️.ts` is no longer reachable here (verified by the captured path list); the worker failure was a stale/mixed replica state (workers 530k-690k events behind) of the 09:00 `used` edit. Not reproducible as a refusal in the current tree.
2. m14 `lstat .cache/b/d/m/j` ENOENT: `prepareBootstrapWorkspaceV1` (launcher/📥️install/🔗️workspace.mjs) `realpathSync`s the managed `node_modules` symlink; when the dependency image generation is gone (reset/not yet provisioned) the link dangles and the native stage (which precedes the dependencies stage) dies. Inferred from code + log; m14's tree not inspected.

## Done
- 🔗️workspace.mjs: a managed `node_modules` link whose target is missing and lies inside the dependency namespace is unlinked; bootstrap then creates the local workspace links. Foreign dangling links still refuse.
- install tests: new test for dropped dangling managed link + refused foreign dangling link.
- closure-law tests: new law "tooling authorizer closures capture without a test runner or installed package" (runtime + script entries); the older remote-worker law was too broad (failed on the harmless declarations file) and now forbids exactly `vitest/🟦️.ts`.

## Verified-by
- `repo test-file` install tests: 10/10 pass (incl. new).
- closure-law: first run reproduced 2 failures from the over-broad filter (declarations path only, no node_modules); rerun after narrowing: 10/10 pass.

## Not done
- m14 not reproduced on a real dangling image; m02/m08 refusal not reproducible in current tree. 
- INSTALL REQUEST (WSF): launcher/📥️install/🔗️workspace.mjs (native bootstrap seed path; consumed at worker native stage via replica, no daemon change).
