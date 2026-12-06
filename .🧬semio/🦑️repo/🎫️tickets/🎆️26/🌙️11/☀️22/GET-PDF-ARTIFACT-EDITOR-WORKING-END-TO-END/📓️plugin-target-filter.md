# Plugin target filter `stdio-pdf-1-7`

Failure: `repo run @semio-tech/framework-os-dev:plugin -- stdio-pdf-1-7` -> `no program build targets for filter "stdio-pdf-1-7"`.

Cause (not a rename, moved manifest or broken catalog): the plugin build plan (`🔌️plugin/🏗️build/📋️plan/🟦️.ts`, `resolvePluginBuildTargets`) reads its rows via `readCatalogBuildTargetsV1`/`readGeneratedCatalogProjection`, which return an EMPTY catalog when `SEMIO_PLUGIN_CATALOG` is unset (`📇️registry/📖️catalog-view/🟦️.ts`, `runtimeCatalogProjectionRootV1`). The catalog root is now always caller-supplied. Generated playground targets (`build-<variant>-react`, ...) get it injected by `🎮️playground-targets/🟨️.mjs` (~l.331), but the bare `plugin` target (no variant in its name) does not, so the filter matches nothing.

The catalog itself is intact: `✏️s/🧑‍💻dev/🧩️catalog/🤖️generated/🎠️playgrounds.json` has variant `stdio-pdf-1-7` -> crate `stdio-pdf` (app `s.stdio.pdf@1.7/*#editor`) and `🗂️sources.json` has `stdio-pdf` with directoryName `📘️stdio-pdf`. The id `stdio-pdf-1-7` stays the contract.

Fix: `T/acceptance.ts` setup step now passes `SEMIO_PLUGIN_CATALOG=<root>/✏️s/🧑‍💻dev/🧩️catalog/🤖️generated` in the build env (the router's `--catalog` flag is the equivalent).

Verification: static only (python read of the generated JSON confirms the row and source). No bun on PATH in this shell and node cannot strip this TypeScript, so the resolver was not executed; rerun the acceptance setup step to confirm.
