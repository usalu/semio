# 🧱️ Half-sent changes: new files are held back by the committed-history check

23 December 2026, about 19:50. Cause read from code and journals; **not reproduced** and not confirmed on m11 itself.

## Finding
- A put without a base and without a manifest head is published only after `committed_paths` (one `git log` over the whole history, limit 10 s for tip lookup and log together) answered. On an error or time-out, a path with no journal event is **retried, not published** (`🔄️engine-refresh/📮️publish/🦀️.rs` ~580-600; the TypeScript twin `replayLookupV1` line ~2395 does the same, although its doc comment says such a path publishes).
- The reason `history` raises no fault. Only the reason `limit` does. So the hold is silent; it shows only in `.cache/f/held-puts.json` (`repo replica status` on that machine).
- Edits have a base and skip the check, so they keep flowing: the change arrives half.

## Evidence
- g1-m11 since its daemon start (~18:33): 0 new files, 142 edits. `empty-state`, `gallery`, `tree`, `house`, `car`, `character`, `crate` are in no journal of m11 (the hub journalled `empty-state` and `gallery` at 19:35, apparently copied by hand).
- g1-m11 is very slow: loop turns of 1 to 7 minutes, "published after 3420151 ms", 0 completed walk, sweep and file passes.
- Today per hour, new/edited: m14 0/186 (15 h), 0/138 (16 h), then 327 new at 17 h; m01 0/362 (14 h). Other machines and hours publish new files normally, so the hold is per machine and lasts while the query fails.

## Not the cause
- The watcher: FSEvents reports a tree renamed into place as one directory event, and the daemon lists the whole subtree; copied files are reported one by one. A full walk would not help either: it feeds the same publish step.

## Fix (Rust, needs the next binary; engine files belong to agent 938be06a)
1. Keep the set of paths any commit touched, per tip, built once in the background and extended by new commits. No time limit inside a publish turn.
2. Until that set exists: a path with no journal event of any origin and a file time newer than the tip commit publishes.
3. Raise a fault for the reason `history` and attest the held count, so `fleet status` and `why-not-ready` show it.

Test vector: history query fails, path has no journal event, file newer than tip -> published; file older than tip -> held and reported.

## Earlier cases of today
- Fit the pattern (an edited file names a new file that did not arrive): the half-sent findings of g1-m14, g1-m01, g1-m02 and g1-m21.
- draw 04:03, svg 07:42, replication 15:16, remodel testkit: **not checked one by one**; the files and senders were not identified.

## Pack check on m11
- m11 hashes a 9.2 GB pack (128 MiB a publish turn, about 72 turns). The progress is in memory only; `pack_turn` removes it before reading, so a read error or a restart starts over.
- The fleet already holds this pack (hub journal 18 December, blob present), so a finished check should adopt it and upload nothing.
- Not confirmed as the reason for the failing history query: the replica only reads the pack, git can still use it.

## Making the hold visible (TypeScript, staged)
- `~/.local/share/semio/held-puts-publication-stage`: the cache sidecar publishes count, reasons, five paths, since when and passes to `origins/<origin>/held-puts.json`; more than two passes is a finding. Not landed.

## Overlap of the staged fix with unpublished work on g1-m03 (agent 938be06a)
- Also edited on m03: `🌿️git/📚️committed/🦀️.rs`, `🌿️git/🟦️.ts`, `🔁️replica/🟦️.ts`, `🔄️engine-refresh/📮️publish/🦀️.rs`, `⚙️engine/🦀️.rs`. Not on m03: `objectsum`, `engine-history`. Compared with the morning copy under `unpublished-edits-2026-12-23/g1-m03`.
- **m03 already solves the same problem, and better:** `🌿️git/🗂️history-paths` (187 lines, with tests) keeps the set of all committed paths per tip in `.cache/f/history-paths.txt`, built in chunks in the background with progress and cancellation; `publish` asks it instead of running `git log` within 10 s. It also shows pending paths (`show_pending`). The staged `TouchedIndex` duplicates it and should be **dropped** in favour of m03's module.
- Still useful from the stage: keeping the pack check across read errors (`objectsum`, not edited on m03), and the fault for a silent hold if m03's `show_pending` does not cover it.
- Not merged: m03's module is woven into its other `publish` and `engine` changes, so taking it means taking agent 938be06a's unfinished work.
- To keep when m03 publishes, not in live: drift repair control (`repair_drift`, `stop_repair`, `resume_repair`), take-over and held change sets (`applyTakeOverV1`, `changeSetHeldV1`), private-key hold (`unless_private_key`), history progress (`computeHistory`, `loadHistory`, `gitBehindV1`, `temporaryCheckoutV1`).

## g1-m07, 23 December 20:45 (asked by fleet-native-green)
- m07 published nothing between 22 December 05:40 and 23 December 20:20 (gap in its journal). Since the reboot it publishes again, including edits of 22 and 23 December: 169 events in 23 minutes.
- New files: none of the reported ones came from m07 (they are live because g1-server placed them). Fits the known cause (10 s `git log` gate under load 10).
- Two plugin manifests (`🖥️host`, `🗃️document` `Cargo.toml`, written on m07 on 22 December): edits, never journalled by m07, placed from g1-server at 20:43. **Cause not established.** Guess: no base left in m07's register, so they take the same history gate. The held list lives in `.cache`, which the mesh does not serve; `held-puts-publication-stage` would show it.
