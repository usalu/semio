# Port: a rewrite that sets the modification time back is found by its change time

Replaces the earlier version of this patch, which put the change time into the identity instead of the modification time: a
rename or `chmod` would then have changed the identity, and the first advance would have copied the whole closure again (147 s).

## Rule

The identity stays `size:mtime:inode:x:link`. A file whose identity is the saved one is read and hashed only when its change
time is not older than the last consistent observation (`advancedAtMs`, else `verifiedAtMs`, less
`incremental.rewriteSlackMilliseconds`). It counts as changed only when the bytes hash differently. No format or protocol
change, no full copy after the move.

Applied in: the native `apply` and `compare` (advance and full verify), the TypeScript advance (feed candidates, listing,
batch) and `snapshotNamedInSyncV1` (named files are always read).

## Order in turn 5 (from the repo root, each with `git apply`)

1. `ports/snapshot-lane/package.patch`
2. `ports/snapshot-lane/wiring.patch`
3. `ports/snapshot-identity/changes.patch` (needs 1 and 2)
4. `ports/snapshot-workers/changes.patch` (independent; the inventory binary embeds the number)

Regenerate 3 on a tree with 1 and 2: `python3 -I build-patch.py <tree> <this folder>`.

## Checked

On the rehearsal tree (turns 0a to 4 applied): all four apply in this order; the new cases (`🩹️apply/🧪️tests/🕰️rewritten`,
Python as oracle) pass 5/5; advance, shared generation and bless pass with them (60 of 61; the one failure is the refusal
"locked Python test environment is not usable"). Rust parses with `rustfmt`, not compiled.

## Limits

- Native on Windows reads no change time, so the rule finds nothing there; the TypeScript route does (Node reports it).
- A rewrite that no feed or journal named and that is older than the last advance stays unseen by the full verify walk.
- A mass `chmod -R` reads each touched file once; nothing is copied.
- The TypeScript listing route (no feed, no native binary) now takes one more `lstat` per unchanged file (not measured).
