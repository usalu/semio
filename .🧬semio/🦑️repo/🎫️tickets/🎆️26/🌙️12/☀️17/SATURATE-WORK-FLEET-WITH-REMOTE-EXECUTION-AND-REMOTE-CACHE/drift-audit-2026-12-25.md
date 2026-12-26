# 🔭️ Drift audit reverted bundle-b (25 Dec 2026)

All times UTC.

## Cause

The replica did see the files. It was told not to publish them, and the audit does not look at that order.

1. `repo land batch` wraps every stage in a change group (`🚉️land/🧩️group/🟦️.ts` → `🧩️change-group/🟦️.ts`), which writes held rows to `.cache/f/conflicts/events.jsonl`.
2. `releaseGroupV1` (line 171 ff.) frees the rows first and records `group-released` only afterwards, and it takes no lock.
3. `reassertGroupsV1` (line 97, called by every guard turn at `🛡️guard/🟦️.ts:84`, also in `observe` mode) ran in that window without a lock, saw an "open" group with free rows and held all 74 members again.
   Log rows of `group-1798185782436-dfu4w3`: detected at `…436`, resolved at `…546`, detected again at `…547`, one millisecond after the recorded release time.
4. No open group names these rows any more, so nothing ever frees them. 71 are still held (3 were freed by the later `any-absent` group).
5. The publisher skips a held path silently (`🔄️engine-refresh/📮️publish/🦀️.rs:555`, `continue`; no retry, no ledger line, no unpublished-edit record). Walks report `0 published`.
6. The audit's `waiting` test (`🔄️engine-refresh/🔭️drift/🦀️.rs:58`) does not ask the conflict log. After `quietSeconds` (900) the first slice to reach each file (from 08:21) restored the old head.

What separates the files: of 74, 49 were modified and 25 new. All 71 never published are held. 46 modified files were reset. The 25 new files have no fleet head, so the audit skips them: they stayed on the hub **and exist on no other machine**. The 3 others (`remote-operation` client, `waiting.json`, `waiting.test.ts`) were re-grouped by `any-absent` and published with its content.

Measured: every other landing since 24 Dec 23:26 published 100 % of its files, bundle-b 0 of 74. The daemon was not restarted (pid 50093 since 24 Dec 19:54). Modification times were fresh (08:03:02), so clone, rename or preserved mtime play no part.

Inferred: the reassert came from the guard (its only caller; its log shows open paths 127 → 198 across 08:03). The window is wider for large groups, which is why the 74-file group was hit.

## Stages (all under `~/.local/share/semio`, none landed)

Suggested order: `land-publish-stage` first (it closes the race), then `bundle-b-return-stage`, then `drift-audit-rust-stage` with the next replica binary.

- `land-publish-stage`: lock and in-lock read for release and reassert; sweep that frees holds of groups recorded as closed (and hints them); `repo land` and `land batch` wait for the replica's journals to hold every applied shared file, report progress, can be cancelled, and exit 1 with `unpublished` paths otherwise (`🚉️land/📡️published`).
- `bundle-b-return-stage`: 45 of the 46. Every base equals live equals the pre-landing content; no merge was needed. Left out: `remote-operation/🧪️tests/no-cut.test.ts`, already contained in `named-queue-wait-stage`.
- `drift-audit-rust-stage`: the audit leaves every path the conflict log holds alone, restores only bytes the path held before (ring or lineage) and hands new bytes to the publisher. Not compiled.

## After landing

- The first guard turn or landing on the new code frees the 71 holds; the 25 new files should then publish. Check: no held `change-group` rows without an open group, and journal events for the 25 paths.
- `no-cut.test.ts` stays held until then, or until `named-queue-wait` groups it again.
- Not changed: the silent `continue` for held paths in the publisher. A held file should show in `unpublished-edits.jsonl`.

## Test results (`repo stage test <stage> --language=en -- <files>`)

- `land-publish-stage`: exit 0 (publication 3, land group 3, change group 18, land flow 83). The new race test fails against the live change-group code and passes on the staged one.
- `drift-audit-rust-stage`, TypeScript tiers test: exit 1, 682 pass, 2 fail, both because the live schema lacks `contentOrders`, which the fixture holds. Rust not compiled.
- `bundle-b-return-stage`: exit 1. `selection/👁️watch/🎟️phase`: 7 pass, 13 fail, the same counts as on live. `os/dev/🧹️config`: 4 of 59 fail, not compared with live.

`land-publish-stage` and `bundle-b-return-stage` were handed to `common-batch-3-stage`.

## The 25 files, 26 Dec 07:27–07:30

All 25 were held by the closed group `group-1798185782436-dfu4w3`, with no journal event. Released with `repo land change begin <25 paths>` and `repo land change publish anyway`; contents unchanged. Published 07:28:52 (2) and 07:29:01 (23); sha256 equal on g1-m07 and g1-m11 for all 25.

## Applying `common-batch-5a1-stage`

The apply runs the old change-group code, so its 171 files can be held again. Within 10 minutes of the apply (the audit resets after 900 s): `repo land change status --language=en` (new code frees orphan holds), then `python3 -I <ticket>/land-gates-5a/check-arrival.py`. If paths are still `held orphan`: `repo land change begin <those paths>`, `repo land change publish anyway`, check again.
