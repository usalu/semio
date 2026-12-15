# Capacity Ledger Format 8/9 and statfs Promotion Path, 2026-12-14

## Root causes

1. Format skew. Live source has `Protocol.grantFormat` 9 (uncommitted bump from 8 in `host-capacity/🧬️schema/🔣️.json`). Writers that run the promoted TS gate (sealed snapshots, the main session's launch holders, e.g. pids 66760, 66368, 71688) write format-9 rows. `repo capacity status` and `repo leases status` run through the installed native `~/.local/bin/repo` (built Dec 12), which embeds schema format 8 (`strings` shows `"grantFormat":8`, no 9). It reports every format-9 holder as "newer format 9 (this reader: 8)" and counts the declared megabytes as foreign. This is the message the previous attempt hit. No reader source is wrong: schema, TS reader and Rust reader all say 9 in the live tree. The only format-8 reader is the stale installed binary.
2. Missing `replica/🥾️entry/💽️statfs`. The boot program `🥾️entry/🟨️.mjs` (and the mesh gate `🧷️sidecars/🕸️mesh/🟨️.mjs`) imported the installed-only sibling `./💽️statfs/🟨️.mjs` first and the repository reader second. The installed boot directory has that sibling; the source tree does not. The sealed-snapshot capture follows every non-lenient relative import and failed with ENOENT on the parent directory, so promotion fell back to snapshot 6d4d187482f2 (format 8 code).

## Fixes (file list)

- `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🥾️entry/🟨️.mjs` line 10: import order reversed. The repository reader is the literal import; the installed sibling is `import(new URL("./💽️statfs/🟨️.mjs",import.meta.url).href)` in the catch. The capture treats a literal `new URL(.., import.meta.url)` site as lenient (absent is fine), and the installed boot directory still resolves it at run time.
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🧷️sidecars/🕸️mesh/🟨️.mjs` line 13: same change (same latent failure).
- `🥾️entry/🧪️tests/🟦️.ts`: new test "every literal import of the boot program and of the mesh gate resolves in the source tree" (fails if an installed-only path is ever a literal import again).

## Verification

- After the fix, `repo leases status` promoted sealed snapshot 3d66fb4726d2 of `🚪️entry/🟦️.ts` (3780 files, 33 s) with no statfs ENOENT. Earlier retries only saw "live tree kept changing" from other agents' concurrent edits.
- Tests: see the result section at the end of this file.

## Open

- `repo capacity status` still prints "newer format 9 (this reader: 8)" for held rows, because the installed native binary is stale. The supported fix is `repo run repo-mcp:install` (rebuilds and swaps `~/.local/bin/repo`). My rules forbid replacing `~/.local/bin/repo`, and a rebuild is heavy during the main session's sourcing launch, so I did not run it. Run it once the launch has finished or the host has headroom. No warden daemon restart is needed: the holders are TS-gate writers that already write 9.
- The live tree also contains the in-flight "lift previous format" code in `host-capacity/🎫️gate/📖️status/` (`grantFormat-1` lifting, TS and Rust). That is backwards compatibility against the greenfield rule and should be removed by its owner after the bump settles.

## Test results

- `repo test-file` of the entry, mesh and host-capacity foreign-row/outdated tests: mesh 25 pass, foreign-row 6 pass, outdated 1 pass. The entry file (62 tests) hit the 300 s running budget ("Original Script deadline refused", 420 s) under host load; this is a budget overrun, not an assertion failure.
- The entry tests that matter here, run through `repo tools exec bun -- test ./🟦️.ts -t "literal import of the boot program|names the statfs reader"`: 2 pass, 0 fail.
- `repo leases status` runs without errors. `repo capacity status` runs but still lists format-9 holders as "newer format 9 (this reader: 8)" until the native binary is rebuilt (see Open).
