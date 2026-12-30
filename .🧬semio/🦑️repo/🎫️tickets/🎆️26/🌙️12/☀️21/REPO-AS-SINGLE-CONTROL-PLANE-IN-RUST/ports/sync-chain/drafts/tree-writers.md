# Writers into the tree

State: the frozen tree plus the patches up to `tree-writers-rust.patch`. The full list, one row per function with its number of writing calls and a reason, is `🤝️shared-worktree/🔁️replica/🧱️tree-writers/📇️writers.json` (added by the patch). `🧪️tests/🟦️.ts` beside it is the completeness check.

## The former 42 open rows

| Rows | End |
|---|---|
| publish (rebaseline delete, merge write, delete conflict), compare sweep, drift drop, drift `settle_unlisted`, jump `move_lacked` | primitive (`replace_held`) |
| `rounds` take-back, `quarantine` | primitive; the replaced content is copied to `lost/` first |
| `undo` (files and links) | primitive; temporary below `.cache/f/tmp` |
| returns `explain` | primitive |
| update `pin`, native `stage`/`mark`/`build`/`write_atomic` | harmless: the entry directory of the account, outside the tree (`SEMIO_FLEET_ENTRY_DIR` could point it elsewhere; nothing checks that) |
| native `command` (the command of `build.json`, run in the worktree) | named fault: its writes are not controlled. With the cargo config of this repo they land in `.cache/b/…`, ignored by `.gitignore` rule `.cache` |
| sidecar `begin`/`detached` | named fault: programs of their own, not controlled. The TypeScript sidecars were only sampled with a search, not read |

## Other named fault

`conflicts::retrieve` copied a blob over any target without judging it and had no production caller: removed with its test lines. The TypeScript `retrieveConflictV1` stays, `--show --out` calls it.

## Command and daemon at the same time

`replace_each`, `retire`, `recover` and `rename_spelling` take one OS file lock, `.cache/f/sets.lock`. A command waits for the daemon's call and the other way round, and a recovery only ever meets calls of dead processes. A holder that hangs is not waited for: a call waits 2 s once, then only tries until it got the turn again; the daemon goes on and tries again next turn (the jump fails and is retried, so it never publishes the file it could not move).

A replaced file keeps its mode; only the executable bits follow the new content. The daemon now recovers at every apply turn, not only at start, so a command that died is finished by a running daemon.

## Read

183 functions that remove, rename or overwrite were read: 155 as whole bodies (under 28 lines) and the 28 longer ones at their writing calls and the lines that name the target. Functions that only create or start a program were classed by pattern.

## Limits of the check

Rust only, the two roots in `📇️writers.json`. It sees the calls it knows (`fs::…`, `File::create`, `OpenOptions`, `set_len`, `set_modified`, `set_permissions`, symlink, swap and copy helpers, `Command::new`), not a write through a handle opened elsewhere or through a new helper of another name. It counts calls per function, so an edited path inside a listed call is not seen.
