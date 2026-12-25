# 🔎️ Why created files do not arrive on g1-m07 (2026-12-22, measured 16:25–16:45)

Read-only investigation. No daemon, source file, git state or other machine was changed.

## Result

The fault is at the **publisher**, not in receive or apply on this Mac. Two independent holds.

### A. Six members publish nothing at all (receive-only, "unsealed")

Proven:

- `<store>/v1/origins/<m>/attest.json` says `publishGround: "unsealed"` for g1-m01, m02, m06, **m07**, m13, **m14**.
- Last journal event: m07 05:48, m14 05:57, m01 05:59. Edits and new files are both affected (hence the ~90 edited mcp files of g1-m14).
- The binary these members run (`fb1d489b…`, source `e13d499a…`) **is** sealed now: `v1/bootstrap/code/e13d499a…/sealed.json` lists exactly that sha256.
- The daemon decides this once at start (`🔁️replica/🏃️daemon/🦀️.rs:246`). The current source rechecks every 60 s (`SealRecheck`), but the running binary lacks it: it contains `daemon.unsealed`, and neither `daemon.sealed` nor `sealRecheckMilliseconds`. It therefore stays receive-only until restarted.

Not known: why the start-up look failed at about 05:57. Inferred: a transient store read failure. `store_holds` swallows read errors and reads every one of 683 `bootstrap/code` directories (my scan of them took almost 2 min over NFS, most without `sealed.json`).

g1-m21 published nothing from about 08:30 to 15:00 and g1-m22 from 06:30 to 15:30. A healer restarted m21 at 15:21 ("no progress for 386 min"). That explains `guest-document-codec/…/Cargo.toml` (written 13:57, published 16:03). That they were unsealed in that gap is inferred.

### B. New files are held while `git log` of the worktree fails

Proven:

- `publish/🦀️.rs` (about line 489): a put with no base and no journal head asks `committed_paths` (`git log --name-only` over the first of `refs/heads/main`, `HEAD`). `Err(_) => retry`. Edits have a base and never reach this branch.
- The TypeScript twin publishes in this case when no other origin has a head (`🔁️replica/🟦️.ts:2376-2383`). The Rust engine diverges.
- On g1-m07 `git log HEAD` fails: `unable to read tree 2ddb153dc5b33f864dafdd2e9fd6dcc4050db443`. `HEAD` is `a654c062`, committed 16:01:17; its ref was published by g1-server at 16:02:14 and applied here at 16:02:23. `HEAD~1` reads fine. Still failing at 16:44.

Inferred (other machines' `.git` is protected from the fleet gate):

- g1-m18, m11 and m21 have the same gap. Puts without base / with base in the hour before 16:02:14 and after it: m18 47/291 → **0**/57; m11 17/13 → **0**/7; m21 84/244 → 11/247, the last new one at 16:04:10.
- `pixels/📸️jpeg/✍️encode/🦀️.rs` (g1-m18, written 16:02:37) is in no journal at 16:44, while m18 published `📦️packages/🦀️rust/🦀️.rs` at 16:03:55: the `mod` line arrives, the file does not.
- The running binary has this branch (it contains the committed-history code; the publish source was edited after the binary was built, so this is not certain).
- g1-m15 and m22 still publish new files, presumably because their history reads.

Not known: why the ref arrived without its tree. No loose object `2d/db15…` is in the last 30 journal segments of g1-server.

## Per file

| File | Origin | State |
| --- | --- | --- |
| `guest-document-codec/…/Cargo.toml` | m21 | held until the restart (A), published 16:03 |
| `neural/…/🗺️mapping/🦀️.rs` (15:56) | m22 | still queued, published 16:31 (slow turns: hot tier 410 s, publish p95 570 s; inferred) |
| `pixels/📸️jpeg/✍️encode/🦀️.rs` (16:02) | m18 | held (B, inferred), not published |
| `mcp/🖥️ui/📄️paged-result/🦀️.rs` and ~90 mcp edits | m14 | held (A), not published |

Nothing was found to be **dropped**. Excluded: ignore rules (`git check-ignore` matches none), path length (at most 180 characters), receive/apply on m07 (incoming queue 258 → 11 during the measurement, apply p95 224 s), watcher handling of new folders (renamed directories are expanded in `📡️tiers`).

## What this means for g1-m07

- Nothing edited here since 05:48 has left this Mac, this report included. `.cache/f/unpublished-edits.jsonl`: 193 paths, 105 with a different fleet head, 88 with none.

## Actions (none taken)

1. Operator restarts the replica of g1-m14 (then m01, m02, m06, m13) with the fleet's `restart-replica`; check `publishGround: "ok"` in `attest.json` afterwards, since the start-up look can fail again.
2. Restarting m07 is what lets its own work out. Copy the changed files aside first: the 105 paths with another head may be judged stale, moved to `.cache/f/lost` and replaced.
3. The archivist or operator delivers the missing git objects (from the machine that committed) to the members whose `git log HEAD` fails. By the code, held new files then publish on the next retry. Not tried.
4. Until then: keep pulling missing files with `repo fleet mesh call <origin> read`. Identical bytes are adopted later without a conflict.
5. Long term: promote a native build with `SealRecheck`; apply the patch below; make `store_holds` report a read failure instead of "not sealed", and prune unsealed `bootstrap/code` directories.

## Patch (not applied, not compiled, test not run)

`/private/tmp/claude-501/s/057596220818/scratchpad/replica-fix/unreadable-history.patch` (`patch --dry-run -p1` passes). Unreadable history now holds a new file only when the journal is unreadable or another origin has a head with other bytes, as the TypeScript twin does. It adds a Rust test with a JSON case file.
