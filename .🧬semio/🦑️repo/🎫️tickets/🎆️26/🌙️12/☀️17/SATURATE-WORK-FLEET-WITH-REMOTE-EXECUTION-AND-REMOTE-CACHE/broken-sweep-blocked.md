# Broken sweep: why 4094 blocked, 0 ok, and why a round took 91 minutes

Code root: `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/💥️broken/` (abbreviated B/).

## Verdict
The blocked cause was **both**: a real fault that gave no verdict, and a classification bug that turned that fault into 4094 `blocked` rows. A third defect, the row cap, made it impossible for any `ok` row to appear.

## Root causes
1. **Real fault (environment).** Every `repo cargo ... check` run of the sweep failed before it compiled anything:
   - old rounds: `thread 'main' panicked ... mounted/🦀️.rs:16:204: inventory time bound` (the installed `repo` generation 71e53e7a, built while `maximumInventoryMilliseconds` was missing from `cleanup/🎛️command/🧬️schema/🔣️.json`; the key is in the source now, the installed binary still embeds the old schema, reproduced with `repo cargo ... -p note-oracle-codec`). Before that, the "Cargo ingress unavailable (installed repo older than the checkout's Cargo contract)" refusal.
   - after the 03:02 reinstall (generation 691b1e63): `Compiler partition custody refused: Unavailable(Identity)`. The Rust compiler substrate on this host (the darwin compiler partition work in `darwin-compiler-substrate.md`) is owned by other agents; two `repo run repo-mcp:install` runs failed on `admission-tempfail` under load 40 to 60 first.
   This fault is real and still open; it is outside the sweep.
2. **Classification bug (B/🟦️.ts `brokenMergeV1`, B/🏃️sweep/🟦️.ts).** A checked crate with neither an error nor an artifact was marked `blocked`. A run that reported no unit at all (panic, refusal, manifest error) therefore blocked all 5038 crates, and the pseudo row `(check)` was the only `broken` one. The earlier "retryable refusal as blocked" change in compile health made this worse: a retryable stderr skipped the `(check)` row but still left every crate `blocked`. `blocked` is only true when cargo skipped a unit because a dependency failed.
3. **Row cap.** `limits.maximumRows` was 4096 and rows sort broken, blocked, unchecked, ok. 2 broken + 4094 blocked = exactly 4096, so ok rows were cut off the board even when units were checked (earlier rounds showed `1 ok`). The workspace has 5038 crates plus the TypeScript units.
4. **Stale pseudo rows.** `ts:(typecheck)` never cleared (its directory mapping was re-added from the previous rows on every merge), and a failed typecheck marked the checked units `ok`. A single changed path under `.🧬semio/` (ticket files, outside the manifest roots, symlinked in the snapshot) made `repo typecheck` refuse the whole call with "Path is outside the checkout".

## Why a round took 91 minutes (5457 s) and idle rounds were slow
Measured on g1-server at load 55 to 63 (probe `broken probe`, scratch):
- crate index walk 90 s plus TypeScript index walk 79 s, **every round, also idle ones** (`✏️s/🔌️plugins` alone is 240k entries, 156k directories; the walk is synchronous and blocks the event loop);
- snapshot acquire 189 s cold (queue behind other snapshot users, lane refresh of 207k files);
- `repo typecheck` with importers: 345 s for 6 files, 455 s for 19 (it asks the fleet for an idle worker, then runs `typecheck:local`);
- a failed publish (the store gate verdict aged out during the long check, or "does not answer" under load) threw away the whole round.
The sweep runs at nice 19, so under load 60 all of this stretches several-fold. The log had no per-phase times, so the 91-minute round cannot be split afterwards; the likely sum is two uncached walks, a queued snapshot, a typecheck near its 15 minute cap, and a starved process. It is now measured every round (`sweep.phases`).

## Fixes (all under B/)
- `🏃️sweep/🟦️.ts`
  - A run counts as a verdict only if it reported units (an error, an artifact, or exit code 0). Otherwise it is a fault: the units keep their rows, no `blocked`, a non-retryable stderr becomes the `(check)` / `ts:(typecheck)` row, the dirty keys are re-stamped and retried after `sweep.retrySeconds` (180 s), a text `sweep.fault` says why. Same for typecheck.
  - `brokenReconcileBlockedV1`: a `blocked` row needs a broken crate among its dependencies, else it is `unchecked` again (heals the stale 4094 rows without a migration).
  - `brokenIndexesCachedV1`: one combined walk for both indexes, kept for `sweep.indexSeconds` (3600) and rebuilt only when the journal names a `Cargo.toml` or `package.json`.
  - TypeScript paths without an owning package (tickets, anything outside `✏️s` and `🧰️framework`) are not sent to the type checker; a fault row no longer feeds the directory mapping.
  - Publishing retries (`publishAttempts` 6, `publishRetrySeconds` 20) before a long check is lost.
  - `sweep.phases` line per round (index, snapshot, Rust, TypeScript, publish seconds); "did not finish" now says timeout, aborted or error and how long it ran; a signal that was already aborted before the child started is now honoured (it ran to the time limit before).
  - `full` always re-arms the workspace check.
- `🟦️.ts`: `brokenWalkManifestsV1`, `brokenAddCrateV1` (shared walk).
- `🔷️typescript/🟦️.ts`: `brokenIndexesV1`, TypeScript index uses the shared walk.
- `🔣️.json`: `maximumRows` 16384; `sweep.indexSeconds`, `retrySeconds`, `publishAttempts`, `publishRetrySeconds`.
- `📖️texts/🔣️.json`: `sweep.phases`, `sweep.fault`, `sweep.retry` in en and de.

## Tests (bun, 45 pass, both files)
- `🧪️tests/🧫️verdicts/🔣️.json`: language-agnostic cases (clean run, one broken crate blocks only its dependents, ingress panic, older-repo refusal, manifest error), run by `🧪️tests/🟦️.ts`.
- Oracle: real cargo with a broken manifest gives no unit message and the sweep keeps it as a fault (third-party check); existing cargo oracle tests for blocked/ok still pass.
- 5200 crates survive the row cap; reconcile of blocked rows; index cache; child end reasons incl. pre-aborted signal; publish retry. Two existing tests changed meaning: a typecheck fault now keeps the dirty file for retry.
- Type check of the touched files with `tsc --strict` showed no error in B/. `repo typecheck` of the same files was killed by load (timeout), not a verdict.

## Offload
`repo typecheck` already asks the fleet for an idle worker; the logs show it ran `typecheck:local` when no worker answered. Rust units go through the cargo ingress, which offloads rustc units to the remote-execution fleet (fleet status: 11131 offloaded, 10043 fell back); the sweep also shards units over idle machines (`🛰️shard`). Nothing more to wire in the sweep; with the ingress broken no Rust unit reaches the fleet at all.

## State and evidence
- Old sweep (7) stopped after the fix was in the tree; sweeps 8 started with the `env -u` prefix, log `🗑️generated/broken-sweep-8.log`, running in the background.
- Board right after the fix: `2 broken, 0 blocked, 0 ok, 5038 not yet checked` instead of `2 broken, 4094 blocked`.
- First round of the restarted sweep (log `broken-sweep-8.log`): `done in 470.68 s: 2 broken, 0 blocked, 3 ok`, phases `index 17 s, snapshot 8 s, Rust 0 s, TypeScript 445 s, publish 0 s`; fleet status `2 broken, 0 blocked by a broken dependency, 3 ok, 5038 not yet checked`. Non-zero ok and zero blocked, but only TypeScript units: the 5038 Rust crates stay `unchecked` (honest) until the Rust ingress works (`Compiler partition custody refused: Unavailable(Identity)` today, the sweep retries every 180 s and counts them as soon as it answers, no restart needed). The two broken rows are the `(check)` fault row (ingress) and one TypeScript fault/broken row, not crates.
- Typecheck with importers is now the long phase (445 s for 54 paths at load 40 to 60); its 900 s cap stays.

## Open items for others
1. Rust compile substrate: `Compiler partition custody refused: Unavailable(Identity)`; an install that finishes after the schema fix.
2. Load 40 to 60 on g1-server: nice 19 sweep plus installs; consider moving the sweep to an idle machine (it shards, but only g1-server and g1-m07 publish boards, g1-m07 is 13 days stale).
