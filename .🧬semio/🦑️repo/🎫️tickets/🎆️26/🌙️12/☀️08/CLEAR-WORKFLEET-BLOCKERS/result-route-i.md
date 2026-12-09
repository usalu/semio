# Result route-i: bootstrap bun tests refused by a foreign Vitest config

## What failed
`repo test-file [--dry-run]` on any plain Bun test outside a suite table (all five `🥾️bootstrap/🧪️tests/*/🟦️.ts`, also `⌨️cli/🧪️tests/🚪️entrypoint`, `🎛️dashboard/🧪️tests/🌐️language`) was refused with
`The Vitest config ../../🧪️tests/🎚️config/🟦️.ts of ✏️s/🧑‍💻dev/📐️cad/📦️packages/🟦️typescript is not loadable: Uncaptured implementation import refused: .../@tailwindcss/vite/...`.

## Root cause
`readTestFileVitestOwnersV1` (`🏗️build/🔬️test-file/🧪️vitest/🟦️.ts`) resolves a Vitest owner for every `.ts` file that no suite table claims, whatever it imports. `testFileVitestDeclarationsV1` appends the policy's `vitest.foreignProjects` (CAD, React and wgpu renderer packages) after the nearby projects. A Bun file that no nearby config includes therefore walked on into the foreign configs, loaded each one natively, and the CAD config cannot load in that child (`@tailwindcss/vite` import refusal). That load error refused the Bun file. The language-agnostic fixture `🧪️tests/foreign-projects.json` already states the intended law ("a bun file reaches no foreign config") but the code never implemented it.

Not the cause: project.json/ownership inference, a too-broad CAD include glob, or a missing bootstrap target. The nearest owner (`🧰️framework/📦️packages/🟦️typescript`) loads fine and simply does not include the file.

## Fix (files changed)
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔬️test-file/🧪️vitest/🟦️.ts`
  - `testFileVitestDeclarationsV1` takes `foreign` (default true) and only appends `foreignProjects` when set.
  - New `testFileBunSourceV1(source, rules)`: true when the source matches the declared bun-test imports and not the vitest imports (policy-driven, no new constants).
  - `readTestFileVitestOwnersV1` passes `foreign=false` for Bun sources, so a Bun file still consults the projects around it but never a foreign config. Vitest-importing files are unchanged.
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔬️test-file/🧪️tests/🟦️.ts`: new test "a Bun test file never loads a foreign Vitest config ..." (no foreign project is loaded for a bootstrap Bun file, plus `testFileBunSourceV1` truth table).

The Rust fast path (`⌨️command/🦀️.rs`, `🧪️vitest/🦀️.rs`) already resolves Vitest owners only for vitest-importing files and needed no change.

## Verification
- `bun test ./🟦️.ts -t "foreign Vitest config"` in `🔬️test-file/🧪️tests`: 1 pass, 0 fail.
- Direct call of `readTestFileVitestOwnersV1` with the real loader on the status and toolchain bootstrap files: returns no owners, no refusal (before the fix it threw the CAD refusal).
- Sample of 19 `🏗️build/*/🧪️tests/🟦️.ts` files, `repo test-file --dry-run`: all route to their `build:*` suites correctly (table-owned files never reach the vitest resolver, so they were never affected).
- NOT yet confirmed through the `repo` binary: `repo` runs the sealed snapshot (promoted 03:49, 256 unpromoted live changes), so the fix reaches `repo test-file` only after a landing or `SEMIO_REPO_SEAL=promote`. I started `SEMIO_REPO_SEAL=promote repo test-file <toolchain> <status>` (run `20261208T105345045Z-94443-e9ymbl` under `.cache/f/runs/`); at report time it was still promoting snapshots (slow under fleet load) and had not run the tests. Until promotion completes, `repo test-file` on these files still shows the old refusal; after it, rerun the two files and the result is authoritative.

## Notes
- Promotion by this lane was a side effect of verification only; no git commands were used.

## Update: real run through `repo` after promotion
`SEMIO_REPO_SEAL=promote repo test-file <toolchain> <status>` routed both files as plain Bun tests (fix confirmed through the binary):
- `🧰️toolchain/🟦️.ts`: PASSED (45 pass, 14 skip, 0 fail).
- `🚦️status/🟦️.ts`: FAILED 2 (exit 127), a second, independent defect: the test was stale against `🥾️bootstrap/🐚️.sh`. `repo_bootstrap` now calls `ensure_launcher`, `"$BOOTSTRAP_REPO"` and `"$installed"` directly, while the test stubbed only a `repo` shell function.

Fix: `🥾️bootstrap/🧪️tests/🚦️status/🟦️.ts` now writes a temporary executable `repo` stub (fails with the given status for the given argument line), stubs `ensure_launcher`, and passes the stub as `BOOTSTRAP_REPO` and `verified_repo`; temp dir removed afterwards. `bun test` in that directory: 2 pass, 0 fail (status 75 / 3 pass-through and reached-end both asserted). A final `repo test-file` rerun of the status file was started; if it did not finish, rerun it.
