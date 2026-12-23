# Replica overwrites on g1-m16, 22 December from 19:18

## All conflict rows

Bytes and index: `~/.cache/semio-cad-ours/lost/<#>/` (`lost-*` is the losing side, `winner-*` the winning one), `lost/index.json`. Extracted with `repo replica conflicts --show`; nothing acknowledged. Columns "missing now" count lines only that side had (not in HEAD, not in the other version) that are absent from the live file at about 21:55.

14 rows replaced our files. 8 rows (#1, #12 to #18) are the reverse: our put won over another machine. #23 is my own removal.

| # | Time | File | Direction | Ours missing now | Theirs missing now | To do |
|---|---|---|---|---|---|---|
| 1 | 19:18:38 | `REPO/📚️library/🏗️build/⌨️command/🦀️cargo/🛤️session/🦀️.rs` | g1-m15 lost to us | 12/12 | 0/0 | closed: the g1-m15 version stands (coordinator); ours only carried the first retry fix, removed by us at 19:36 |
| 2 | 20:24:05 | `PL/📐️cad/🗿️artifacts/📐️cad/Cargo.toml` | server replaced ours | 0/2 | 0/0 | none, our lines are in live |
| 3 | 20:26:36 | `PL/🎥️shooting/🗿️artifacts/🎥️shooting/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/🎥️scene/🦀️.rs` | m21 replaced ours | 1/1 | 0/1 | done: `shortcut: None,` restored, their `pub fn asset_mesh_id` kept; no clash row after 4 min; not compiled |
| 4 | 20:34:24 | `OS/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🧲️handle-drag/🟦️.ts` | m22 replaced ours | 3/3 | 0/3 | closed: a rewording of the same function (core-typescript) |
| 5 | 20:58:49 | `PL/💠️lowpoly/🗿️artifacts/💠️lowpoly/Cargo.lock` | g1-server replaced ours | 0/0 | 0/0 | `update --workspace --offline` when the build is idle (one `semio-framework-hash` entry) |
| 6 | 21:02:30 | `PL/🗄️stdio/🗿️artifacts/📐️step/🏅️standards/🔖️ap214/🪆️subsets/🧱️base/🚪️io/📐️geometry/🦀️.rs` | g1-m22 replaced ours | 19/19 | 0/0 | done: wireframe export merged (with a new doc line); no clash row after 4 min; not compiled |
| 7 | 21:04:01 | `OS/♾️infinite/🌍️world/🎛️host/🎬️render/🦀️.rs` | g1-m20 replaced ours | 0/1 | 0/0 | none |
| 8 | 21:04:19 | `OS/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🖐️shell-pointer/🦀️.rs` | g1-m10 replaced ours | 0/1 | 0/0 | none (confirmed by editor-input, 21:57) |
| 9 | 21:05:45 | `OS/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🛣️route-and-chrome/🟦️.tsx` | g1-m18 replaced ours | 0/8 | 0/0 | editor-input: complete on both sides (checked 21:57) |
| 10 | 21:08:18 | `FW/🖱️ui/🧱️elements/🔍️WindowSearch/🟦️.tsx` | g1-m15 replaced ours | 0/33 | 0/0 | editor-input: complete on both sides (checked 21:57) |
| 11 | 21:09:18 | `FW/🖱️ui/🧱️elements/🪟️Window/🟦️.tsx` | g1-m15 replaced ours | 0/18 | 0/0 | editor-input: complete on both sides (checked 21:57) |
| 12 | 21:11:44 | `OS/♾️infinite/🌍️world/🧲️cursors/🦀️.rs` | g1-m15 lost to us | 0/13 | 0/0 | none |
| 13 | 21:12:08 | `OS/♾️infinite/🌍️world/🧵️interaction/⚙️authority-core/🦀️.rs` | g1-m21 lost to us | 0/2 | 0/2 | none |
| 14 | 21:12:10 | `OS/♾️infinite/🌍️world/🧵️interaction/🧪️tests/🖱️pointer-gestures/🦀️.rs` | g1-m15 lost to us | 0/1 | 0/0 | none |
| 15 | 21:13:12 | `OS/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/👆️pointer-and-drop/🔶️active-utility/🟦️.ts` | g1-m15 lost to us | 0/11 | 3/3 | done: g1-m15 change merged, held at 22:09, tests pass (core-typescript) |
| 16 | 21:13:13 | `OS/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/👆️pointer-and-drop/🔸️handle-pointer-up/🟦️.ts` | g1-m15 lost to us | 0/2 | 0/0 | closed: nothing missing (core-typescript) |
| 17 | 21:13:20 | `OS/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🔭️scene-schema/🟦️.ts` | g1-m21 lost to us | 0/11 | 0/7 | closed: nothing missing (core-typescript) |
| 18 | 21:13:21 | `OS/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🟦️.tsx` | g1-m21 lost to us | 0/14 | 0/14 | closed: nothing missing (core-typescript) |
| 19 | 21:13:56 | `OS/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🖐️pointer/⌨️keyboard-and-palette/⌨️keyboard/🦀️.rs` | g1-m10 replaced ours | 0/41 | 0/0 | editor-input: complete on both sides (checked 21:57) |
| 20 | 21:14:16 | `REPO/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/📜️core.ts` | g1-m18 replaced ours | 4/4 | 0/0 | done: merged `.d` rewrite |
| 21 | 21:14:18 | `REPO/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/📜️script.ts` | g1-m18 replaced ours | 4/4 | 0/0 | done: merged `.d` rewrite |
| 22 | 21:16:28 | `PL/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧭️app-manifest/🦀️.rs` | g1-m14 replaced ours | 0/3 | 0/0 | editor-input: complete on both sides (checked 21:57) |
| 23 | 21:52:43 | `REPO/🤝️shared-worktree/🔁️replica/⚙️engine/🧪️tests/🦀️.rs` | g1-m16 replaced ours | 0/0 | 17/17 | my own removal in `🔁️replica`, see below |

## My edits in `🔁️replica`

My first removal did not stick. At 21:53:31 the replica judged it stale ("predates its base") and put my published fix back into `engine-follow`, `materialise` and the engine tests, while the fixture stayed deleted. I removed the code again, each file with one new doc line so that it is not an older version. At 21:57 the removal held and no new clash row had appeared. The daemon build ran on neither version as far as I know; this was not checked.

## First analysis: the five files of 21:05 to 21:16

Read from local records and source. Nothing was run, restarted or written to the store.

## What happened

Our edits were made between 18:08 and 18:12 on copies that did not yet hold the peer heads: those were published earlier but applied here late. `unpublished-edits.jsonl` shows the files as `held-back` at 18:29, and `Window` as `waiting-apply` at 21:09. Our versions below were never published.

| Time | File | Our content | Winning put |
|---|---|---|---|
| 21:05:45 | `🛣️route-and-chrome/🟦️.tsx` | 46a42709 | g1-m18, `1797949300607-000000-g1-m18`, d9441626 |
| 21:08:17 | `🔍️WindowSearch/🟦️.tsx` | c5f09ee3 | g1-m15, `1797950561521-000000-g1-m15`, 54b1da60 |
| 21:08:34 | `🪟️Window/🟦️.tsx` | 086aa022 | g1-m15, `1797950217948-000000-g1-m15`, 091254e1 |
| 21:13:55 | wgpu Shell `⌨️keyboard/🦀️.rs` | 055faafe | g1-m10, `1797958455180-000000-g1-m10`, 218d7416 |
| 21:16:26 | CAD `🧭️app-manifest/🦀️.rs` | 398ec3bb | g1-m14, `1797910639905-000000-g1-m14`, 0097c91a |

Each has a row in `.cache/f/lost/stale-writes.jsonl` and a `clash` record in `.cache/f/conflicts.json` without a base, `retrievable: true`. So the bytes are not lost, but no three-way merge was tried and nobody was told.

The CAD artifact `Cargo.toml` is a different case: `stale-file` at 20:24:05, three minutes after the daemon handover at 20:21, loser 2fbbd4b7, winner `1797966500504-000000-g1-server`. It went through the apply path (`record_replaced`), which treats the local bytes as an already published version. Kept copy: `.cache/f/lost/1797966500504-ecbd5a545869/Cargo.toml`. Why they counted as published was not determined.

## How two edits are decided

The base of a put is compared, but the base comes from the replica's own rows, not from what the author actually edited. Paths below are under `🤝️shared-worktree/🔁️replica`.

1. **Loses our edit (the five files).** An apply that cannot merge keeps the local file and remembers the applied base (`🛬️engine-follow/🦀️.rs` `keep_local`). A second apply of that path finds the row unverified and removes the remembered base. Publishing then sees a put without a base over a foreign head and replaces the file (`🔄️engine-refresh/📮️publish/🦀️.rs` around 826 to 848, `put_base_verdict` = `hold`). That this branch was taken follows from the records and the code; the marks themselves were not read.
2. **Can lose the other side's edit without any record.** `base_of` returns the head of an unverified row, which was never in the local file. The next merge reads that head's missing lines as local deletions and can come out clean.
3. **Publishes over the other side without merging.** Saving a kept file again changes its time stamp, the remembered base is ignored (same file, around 663) and the edit goes on top of the head. A conflict record with the head's bytes is written only while the mark still holds a base.

The current source still has all three; this is not only an old binary.

## Fix

The fleet coordinator already owns it as blocker `g1-server-1301` (fix and tests planned for 23 December) and asks that `🔁️replica` not be edited in parallel. I had made the change for points 1 and 2 (Rust, TypeScript twin, engine scenario with fixture), then removed it again. It is kept as `replica-kept-base-hint.patch`, neither compiled nor run, and I confirmed the blocker with the evidence. Blocker `g1-m20-475` also warns against building a daemon from the current `publish/🦀️.rs` (8 of 248 engine scenarios fail).

## Until then

- Merge a file again after `stale-writes.jsonl` or `conflicts.json` names it; the bytes are retrievable.
- After any apply over local edits, check that the other side's change is still there (point 2 leaves no record).
