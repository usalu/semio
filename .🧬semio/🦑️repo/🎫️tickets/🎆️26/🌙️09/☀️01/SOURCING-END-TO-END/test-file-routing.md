# test-file routing and the capture import guard

## Symptom
`repo test-file <any TS test>` failed with "The Vitest config ../../tests/config of cad/packages/typescript is not loadable: Uncaptured implementation import refused: .../node_modules/@tailwindcss/vite/dist/index.mjs (imported by )", even for the bun:test deletion-guard test.

## Root causes
1. Routing: `testFileVitestDeclarationsV1` appends the policy `foreignProjects` (CAD, renderer react, renderer wgpu) to the candidates of every file. A file no nearer project owns (every bun:test file) therefore evaluated all three foreign configs natively, and one broken config refused the whole command.
2. Guard: `capturedSourceImport` (sealed Bun loader, `build.onResolve`) admits an importer-less absolute import only for installed packages a captured file declares. The CAD config reaches `@tailwindcss/vite` through the workspace package `build-tooling`, which Vite inlines (not captured); Vite then externalizes the package as an importer-less absolute import of its dependency-store path. Nothing declared it, so it was refused.
3. Snapshot ENOENT: not in the capture code. Another agent left temporary `__tr(...)` trace appends (`appendFileSync` of `GET-PROCEDURAL-3D-WORKING-END-TO-END/🗑️generated/trace.log`) in repo sources (tools, budget opening, command host/utility, process cleanup); when that ticket's generated folder is gone the append throws ENOENT inside the snapshot step. The capture itself already treats vanished files as deletions (lstat ENOENT skips, copy retries, observeFile returns null). Not touched: it is that agent's work in flight; remove the `__tr` calls (grep `__tr(` under the framework) or recreate the folder.

## Fixes
- `🔬️test-file/🧪️vitest/🟦️.ts`: declarations carry `foreign`; a foreign project is consulted only for a file that mentions `vitest` (a bun:test or plain file never reaches it); a foreign config that fails to load is refused only when no project owns the file (deferred), a nearest project's failure still refuses at once. Selection stays lazy: nearest project first, one load per config.
- `📥️source/🔏️closure/🍞️bun/🟦️.ts`: new `storeLinked` admits an absolute import whose file lies in a package that `<root>/node_modules/<pkg>` links (symlink) to the same real directory, i.e. a dependency-store package. Real directories under `node_modules`, unlinked store packages and everything else stay refused, so the closed capture and the existing `installed-absolute-without-resolution` case keep their meaning. Third-party store packages are not implementation sources.

## Tests (language-agnostic data plus Bun)
- `📥️source/🔏️closure/🧪️tests/🧭️sites/🔣️.json` + `🟦️.ts`: `store`/`linked` fixture fields and cases `store-linked-through-the-link`, `store-linked-by-its-physical-path` (ok) and `store-unlinked-package-is-refused` (refused, code import). 5/5 pass.
- `🔬️test-file/🧪️tests/foreign-projects.json` + `🟦️.ts`: bun file loads nothing; nearest project loads only itself; a failing foreign config is refused only when no project owns the file; another foreign project may own despite it. The two stale tests that relied on a nonexistent file or a `.rs` file loading foreign configs were adapted. The file has 4 unrelated failures (signed suite x3, CAD native plan: `Duplicate Cargo workspace members[819]` from another agent's concurrent change).

## Proof
- `repo test-file ...deletion-guard/🧪️tests/🟦️.ts`: 9 pass, 0 fail (plain runner), no CAD config loaded.
- `repo test-file --dry-run ✏️s/🧑‍💻dev/📐️cad/🧪️tests/🔬️layering/🟦️.ts`: routes to `vitest` with the CAD config in 0.8 s.
- A real run of that CAD test passed the config stage but waited on the prerequisite `...semio-session-rs:wasm` materialization, stuck on "Waiting for the repo graph service (source.served)"; a host graph-service stall, not routing. Cancelled.
