# Fleet disk pressure: `.cache/t` (g1-m04, g1-m05, g1-m12)

## What `.cache/t` is

`.cache/t` is the folder of the persisted ticket listing and todo indexes (`tickets-<id>.json`, `todos-*.json`, `todo-stamps-*.json`, written by `context-core` `cache_file`) plus, on Linux, the file journal of the checkout (`history.journal`, `history.lease`, `history.read`). The journal is written by `folder_watch::journal::record`, started by `todos::record_changes` (dashboard daemon lifecycle and `repo` planning verbs). Source: `🧰️framework/🔨️modules/📁️filesystem/👀️folder-watch/📜️history/📒️journal/🦀️.rs`.

## Root cause

1. Feedback loop. The recorder watches the whole checkout with inotify. The journal lives in `.cache/t`, which is inside the checkout and is deliberately watched (its ancestors are never skipped, so the barrier of a replay is seen). Every append to `history.journal` and every lease renewal (`history.lease.<pid>.tmp`, rename) raised an inotify event, and the tap appended a line for it: each write caused the next one. On g1-m04 this grew `history.journal` to 132110114816 bytes (123.04 GiB). A reader also replays the whole file (`std::fs::read`), so it grew into a multi-GiB read per listing as well.
2. No bound. A journal had no size limit; it was only replaced when a recorder (re)started.
3. Invisible to every collector. `.cache/t` was an undeclared folder in the storage ledger (`💾️storage/🧾️ledger/🔣️policy.json`), so the mesh gate `collect` (`meshLedgerTreesV1`: only declared `tree` areas), the disk warden, retention, `🧹️build-outputs` and the budget partitions never looked at it. In addition a live, growing file is never "aged".

## Fix

- `folder-watch/📜️history/📒️journal/🦀️.rs`: the tap ignores events of the recorder's own files (`history.journal`, `history.lease*`) in its own folder (ends the loop); the journal is opened in append mode and capped by `LIMIT` (4 MiB); a full journal is replaced by an empty one with a new id (`rotate`), so old cursors answer `None` and callers fall back to the stamp comparison (`Writer::limited` for tests).
- `💾️storage/🧾️ledger/🔣️policy.json`: new native tree area `todo-index` for `.cache/t` (budget 16 MiB, the exact remainder of the native root budget; collect: unused 1 h, quiet 10 min, custody quiet; EN/DE purpose). From now on the ledger-based `collect` of every worker sees and ages it, with no code change on the worker, because the gate reads the replicated ledger policy.
- `🕸️mesh/🟨️.mjs` (`meshLedgerTreesV1`, `meshCollectLedgerV1`): a file that alone exceeds the budget of its ledger area is truncated in place whatever its age (log line `ledger-truncated`). Truncation is the only way to free a runaway append-only file that a process still holds open. Workers keep the budget by themselves once they run this gate code.

## Tests

- Rust (`folder-watch/🧪️tests/🦀️.rs`): `a_full_journal_starts_a_new_one_so_old_cursors_are_dropped`, `the_recorder_does_not_record_its_own_journal_writes` (Linux).
- Mesh (`🕸️mesh/🧪️tests/🟦️.ts`): `collect truncates a file that alone exceeds the budget of its ledger area...`. Run with bun: passes, together with the existing ledger collect test.
- Ledger (`🧾️ledger/🧪️tests/🟦️.ts`): `Law: the todo and ticket index folder ... (.cache/t) is a declared area ...`; the "authored ledger is closed, disjoint and within every budget" test passes. The pre-existing test `budgets resolve exactly` fails on an unrelated `darwinCompilerParent` partition (another change in flight, not touched).
- Rust tests could not be run on this host: `repo test-rust` and `repo cargo` abort at `inventory time bound` (mounted store); `repo test-file` skips the ledger suite because managed uv/python are not installed. The Rust change was reviewed by hand only and needs a CI or other host run.

## Remote collection (mesh gate `collect`)

| worker | free before | free after | freed | note |
| --- | --- | --- | --- | --- |
| g1-m04 | 1.82 GiB | 1.86 GiB | 37.6 MB | 1st call ended with exit 1 and no answer after 142 s (busy); 2nd call ran: bun-install cache 13 MiB, `.cache/f/lost` 27 MiB. `cache/t` 123 GiB not freed: a recorder keeps `history.journal` fresh/open and the installed gate predates the truncation rule. `end-orphans`: 0, `stopped`: no stopped work. |
| g1-m05 | 2.43 GiB (2.61 GB) | 2.43 GiB | 0 | worker is retired; `worktree-cache` 9.7 GiB not aged, ticket outputs (`🗑️generated` wasm/pdb/exe, about 8 GiB visible) kept as "holders-unknown" (Windows has no holder listing, so nothing is provably unheld). Its `cache/t` is 3.93 GiB. |
| g1-m12 | 11.51 GiB | 11.58 GiB | 74.8 MB | diagnostics partition birth 64 MiB, `.cache/f/lost`, run logs. Build images are quiet (13 min), `root/.git` 19.8 GiB is source of truth and not collectable here. |

Honest status: none of the three workers is below its warning/refusal after this run. m04's 123 GiB can only be freed once the recorder that holds the journal ends (idle timeout) or the worker runs the new gate/`repo` code: then the next `collect` removes the aged journal (ledger, 1 h) or truncates it (budget rule). Next steps: after the fix is promoted/adopted on m04, call `fleet mesh call g1-m04 collect` again (expect about 123 GiB), then m05 (`cache/t` 3.9 GiB).

## Other findings (not changed)

- m04 `cache/s` (checkout snapshots, `ret/`) is 63.9 GiB and `root/🌎️hub` 15.6 GiB; `cache/s` is not a ledger area either and is the next largest undeclared consumer.
- m12: `root/.git` 19.8 GiB.
- `fleet collect` (store request) on m04 did not answer within 120 s (busy with `ticket-output` dry-run); earlier `cache-images` collections on m04 failed 9 times with exit 1 (runs in `.cache/f/runs` on m04).

## Files

- `🧰️framework/🔨️modules/📁️filesystem/👀️folder-watch/📜️history/📒️journal/🦀️.rs`
- `🧰️framework/🔨️modules/📁️filesystem/👀️folder-watch/🧪️tests/🦀️.rs`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🧾️ledger/🔣️policy.json`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🧾️ledger/🧪️tests/🟦️.ts`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🧷️sidecars/🕸️mesh/🟨️.mjs`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🧷️sidecars/🕸️mesh/🧪️tests/🟦️.ts`
