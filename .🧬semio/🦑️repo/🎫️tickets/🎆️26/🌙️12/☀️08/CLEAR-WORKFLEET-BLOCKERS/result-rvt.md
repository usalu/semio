# Lane RVT result (12/12 04:50-05:10): repair of the g1-m14 stale puts, why the receiver applied them

Paths relative to `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree`. Action log: `rvt-actions.md`; scripts `stl-tools/rvt-*.py`.

## (1) What m14 published and which puts were stale
- m14 published 1731 non-git events between 04:20 and 04:30 (1503 at 04:25:13, the rest 04:26:31-49), all with a path of its own. Compared with the previous head of each path (highest hlc over ALL origins before m14's event, m14's own earlier events included): 1717 are identical to the previous head (harmless echoes), **14 differ and every one is a put over a delete head**, no later event on any of them: browser-2d-host-view.json (delete by m05 10:36), minimum-wait.test.ts and its fixture (LAW deletes 19:32 / 20:45), 4 `🗣️dsl/🧬️schema/🛫️encoding/🫳️borrowed/*.rs` (23:20), 4 `📦️budget/📥️opening/🧪️tests/📐️layout/*.json` (22:15), 3 `🏡️resident/🧪️tests/*unmeasured-booking*` (18:02, 17:55). Each put's bytes match a historic version of the path (the blob exists in the store; the previous put of the path has the same sha).
- The guard counted 15: the 15th, `🎓️teaching/.../🧍️staffage/.../🏗️structure/🟦️.ts` (bb1ba675), is **not stale**. The guard looked only at other origins (m08's 07:48:29 put 621fa96d), but m14's own put bb1ba675 of 07:48:32 (base 621fa96d) is the real head (m03 07:37:30 put it first) and equals the git HEAD blob. Kept.

## (2) Restore
- All 14 deleted again at 04:53:53 (the previous head is a delete, the files were absent in HEAD): each re-hashed (= m14's sha) and re-stat'ed first (mtime 04:26:48/49 = landing time, nobody touched them since), then removed, plus three directories that became empty. The replica published the 14 deletes (g1-server segment 1461, counted). `minimum-wait.*` and `unmeasured-booking` were still untracked/new in git status, so nothing tracked was lost.
- Nothing else of m14 differs from the head; `lost/` is not needed (the bytes are in the store blobs).

## (3) Why the receiver applied them: the gap
Neither named check can see this case:
- `olderCopyV1` / `is_older_copy` run only when a LOCAL file exists that differs from the inbound entry (materialise `put`), or in the publisher gate of a path with a queued manifest head. On g1-server the 14 files were ABSENT (deleted), so the apply had no local file to classify: it is an ordinary put whose hlc (04:26:47) is newer than the delete (12/11 18:02-23:20). The check also runs on the publisher; m14 runs the OLD native binary, which has neither OLD's beyond-horizon blob rule nor any current gate, and OLD is not installed anywhere yet.
- RCV drops puts of RETIRED origins; m14 had been un-retired (STL, 03:00), so the drop did not apply, and BTS's probation (re-retire on the first differing put) is not installed.
- The **receiver-side stale guards have a hole exactly at delete heads**: Rust `lineage::stale` returns false unless the head is a Put, `lineage::admit` did `lineage.forget(path)` on a delete (the superseded contents are lost), and `hold_stale_puts` (Rust) / `holdStalePuts` (TS) handle `Put` heads only. So any put with an hlc above a delete tombstone, `base` null, is admitted, whatever its content. m14's puts have `base: null` (it had no register entry, it saw the paths as new files).
- Why m14 published them at all is not provable from the store (its tree and register are not readable): the old publisher gate holds a queued path only with a head put it can compare; m14 evidently held no applied delete for them (current None, base null).

## Fix (twins, with tests)
- Verdict `deletedPutVerdictV1(past, blind, authoredDelete, reassert)` (TS `🎣️tiers/🟦️.ts`) / `lineage::stale_over_delete` (Rust): a put over a delete head is held when its content is one the path held before, it names no base, it is not from the origin that authored the delete and it carries no `reassert` marker. New content, a put on a base, the author's own put and a marked restore apply as before.
- Receivers: TS `holdStalePuts` (delete branch, audit row with `head: "delete"`), Rust `hold_stale_puts` (+ `note_held` split out of it); Rust `lineage::admit` keeps the removed content on a delete (`supersede` instead of `forget`; `forget` removed).
- Publishers: a replica that applied the delete (known delete in its register) and writes the old content back marks the put `reassert` (TS `restoresDeletedV1`, Rust kind `Reassert` when current is a known delete and the lineage knows the content), so a deliberate restore is never held. Held puts stay in the store; audited in `.cache/f/held-stale.jsonl`.
- Tests: TS `🔁️replica/🧪️tests/🪦️deleted-put.ts` 4/4 (verdict table, held blind put + audit row + new content applies, marked restore and author put apply, publisher marks its restore), `🧓️stale-ring.ts` 9/9 still green. Rust unit test `a_delete_keeps_the_content_it_removed_so_a_blind_republication_is_stale` in `⚙️engine/🧬️lineage/🦀️.rs` (see Verified below).

## Verified-by
- Ran: TS tests above via `repo test-file`.
- Rust NOT run green: `repo cargo ... test -p semio-framework-replica-engine --lib lineage` (05:12) stops with 2 errors that are a peer's half-edit, `💽️persist/🦀️.rs:135/143` uses `Replica.refresh_previous` and `checkpoint_good`, fields not yet in the struct; the same pass raised no error in my files (`hold_stale_puts`, `note_held`, `stale_over_delete`, the `Reassert` kind, the lineage test), but a compile pass with other errors is weak proof. Re-run `-p semio-framework-replica-engine --lib lineage` once persist compiles (an earlier attempt at 05:04 failed in `semio-framework-value-retirement`, also a peer's edit).
- Store compare: `stl-tools/rvt-compare-heads.py` (14 differ of 1731), files re-hashed before deletion, 14 delete events counted in g1-server segment 1461.

## Not done / follow-ups
- Python oracle and shared fixture have no scenario for this (the scenario DSL cannot publish blindly; the receiver rule is covered by the TS test and the Rust unit test only).
- Not proven: m14's internal reason for the publication. No more un-retiring of old-binary workers (coordinator rule).
- Existing already-landed delete heads are protected only after the install: a receiver on the old binary keeps the hole.

INSTALL REQUEST (RVT): TS replica daemon restart (`🔁️replica/🟦️.ts`, `🎣️tiers/🟦️.ts`) and the native replica engine/daemon (`⚙️engine/🦀️.rs`, `⚙️engine/🧬️lineage/🦀️.rs`), together with OLD/SW2/BTS; g1-server must receive with it before any old-binary worker is un-retired.
