# Turn 4: stamp-verify chain and names-check

`git apply --check` on the live tree, 22 Dec, before turn 3: `stamp-verify/chain.patch`, `names-check/incremental.patch`, `names-check/wiring.patch` all exit 0. Run again after turn 3.

Crates of the round:
- new: `semio-framework-filesystem-stat-walk`, `semio-framework-process-checkout-stamps`
- changed: `semio-framework-checkout-snapshot-lease`, `semio-framework-repo-command-build`, `semio-framework-repo-cli`, `semio-framework-repo-preflight`, `semio-framework-repo-preflight-command`
- shared files: `Cargo.toml`, `Cargo.lock`

`names-check/wiring.patch` also edits `⌨️cli/.. 💻️client/🔌️mcp/🔨️build/📦️release/🟦️.ts`, an area that takes release changes as patches only: confirm before it is applied.

## Coordinator's conditions for turn 4 (22 Dec)
- The `📦️release/🟦️.ts` hunk is approved for this turn. Before applying, `repo fleet status` must show no install running.
- After applying, load `release/🟦️.ts` on its own once and run its tests (a fault there blocks every install).
- The names check must report what it does on a cold store (90 s CPU: progress and cancellation, en and de) and end with a clear message when it cannot run at all, never as "no findings".

## Checked against the conditions, on a scratch clone with both names-check patches
Both patches were regenerated (they now also apply and pass `--check`): the checker's error reaches the release message, no source found fails with its own message (en/de), a starting line says how many files and how many are unchanged, two release tests stub the new gate.
- `release/🟦️.ts` loads on its own. Names tests 23 pass twice; one earlier run had 22 pass, 1 fail under load (which one was not recorded).
- Cold check of the release sources: 2432 files clean, 19.6 s wall, 47 s CPU, progress per batch; cancellation is the release's abort signal.
- Release tests: compare with this baseline (same clone without the wiring), which is already red: `compiler-case` 1, `install-route` 4, `🟦️.ts` 2, `production-preflight` 1 (`managed check refusal`: `checkoutSnapshotShortBaseV1` gets no path), `authored-progress` 1 (order `cut, settled, plan, produce`). The others pass. With the patches no further test fails.
- The Rust gate (`preflight` command) was not compiled or run.

## Applied, 22 Dec
`chain.patch`, `incremental.patch`, `wiring.patch` in the live tree; `Cargo.lock` gained the two workspace crates, `update --workspace --locked --offline` exit 0; `release/🟦️.ts` loads alone.
- Rust round (8 crates): 322 passed, 3 failed. Repaired: two new preflight texts were missing from the `Texts` schema; the checkout-generation worker added one exit (now one line). Re-run of `repo-preflight-command` and `repo-outcome`: 16 passed, 0 failed. The third (`tools::exec` in `repo-cli`, "No such file") is being repeated by "main".
- TypeScript: checkout-snapshot tests all pass, names 23 pass, release tests pass except 2 in `release/🧪️tests/🟦️.ts` (red before the turn, a530e0098d4c0ed57).
- Not run: an install, the preflight command itself with the built binary.
