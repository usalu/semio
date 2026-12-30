# Sourcing: state on 29 December 2026

The site is built in the private source copy `~/t/s26` ("S26": the state before the replica rollback of 27 December plus everything since) and lies in `~/Documents/sourcing.semio-tech.com`, uncommitted. `verify-pages.py` checks every file of that folder against its digest.

## What was wrong and is fixed (28 and 29 December)

| What users saw | Cause | Where |
|---|---|---|
| First rows after 6 to 8 s | geometry job took all turns before the first paint | guest scheduling, shell settle |
| A click during the geometry job answered after 5 to 7 s | ordinary commands waited for the whole job | typed-operation admission |
| An edit or click vanished, cancel hung for ever | the guest threw a complete, pending command away when the next one arrived (`gives_way_to`) | `⌨️command-ingress-turn` |
| Operations stayed at "Cancelling" | acknowledgements and completion receipts lost between two shell loops | `🧵️turn-dispatch` |
| History edit crashed the app | a publication window reported less than was posted in it | `👷️job` |
| Commit as New alternative seemed to do nothing | patches that arrived after the refresh were never painted | `🧺️handle-ui-intake` |
| One reload in ten took 16 s | archive load and waiting geometry job blocked each other | typed-operation admission |
| Ctrl+Z right after a slider drag did not take it back | undo overtook the edit, in the shell and in the guest (order fixed; the missing repaint is open, see below) | lanes, history admission |
| Shift+Ctrl rectangle could not clear a selection | an emptied selection was filled with its targets again (`picked_selection`) | interaction |
| Escape did not close the palette with the Command panel open | dialogs were missing in the Escape order | `🪟️window-pane-exclusivity` |
| Editor button ignored after Copy in the viewer | an operation without an end blocked the role switch | turn delivery |
| "Old holes and checks: 0 kg" in the materials | markings counted as material | `🧱️materials` |
| Phone: unlabelled tabs with Close beside them | phone chrome | `phone-dec28.md` |

New: share image with English and German description, phone layout, developer settings in a group of their own.

## Notes per topic
`settle-dec28.md`, `history-crash-dec28.md`, `journeys-dec27.md` (rounds 3 to 9), `native-tests-dec27.md`, `phone-dec28.md`, `undo-speed-dec27.md`, `boot-dec27.md`, `parts-list-dec27.md`, `masses-dec27.md`, merge reports `merge-*-dec27.md`.

## Tools
`s26-release.sh <tag>` builds everything; `s26-site.ts <folder>` only the shell (40 s); `publish-site.ts <site> <Pages folder>`; `verify-pages.py`; journeys `journeys/groups-dec28.sh`.

## Handover (29 December, stopped at the user's word)

**Pages folder:** build n (`26e071997946c958`), uncommitted. All agents, builds, tests and servers of this session are stopped.

**In S26, not in build n**
- Shell, tested in the browser (first click switches in 6 of 6 runs): role switch after viewer Copy. Built with guest n as `~/t/site/s26-o`, not published.
- Guest, never compiled or tested: a tool overlay refolded in maintenance marks the document dirty, so pool and Details are painted again after an undo. `OverlayPaint::leaves_bodies_stale` in `🔌️plugin/🛠️tool-machine/🦀️.rs`, set in `tool_overlay_retirement_step` (`🧵️instance/🖼️render/📥️staging/🛠️tool-machine/🦀️.rs`), law `🛠️tool-machine/🧪️tests/🖼️overlay-paint`. Run: `s26-cargo.sh <log> test -p semio-plugin-tool-machine --lib` with `WORKSPACE=/Users/ueli/t/s26` through `repo capacity run`.

**Open**
1. Undo right after a slider drag: done in the guest, but pool and Details often keep the old value (one language in each of three controls runs on build n). The change above is meant for it.
2. Rare app crash "replay receiving recovery requires its original native decoder": seen once on build h, not on later builds, but it reproduces natively with `repaint-gap-law-draft-dec29.rs`.
3. The law `curation_undo_redo_then_minimum_set_clear_and_sort_settles` fails now and then at redo (count 2, expected 3); not seen in the browser.
4. Seen once each on build n: "stopped" vanishes after Cancel and the geometry is computed; "No example" after a restock keeps 282 rows; a `+` click during the restock job has no effect.
5. No TypeScript type check was run on S26. The fairness law in `semio-plugin-tests-12-2` fails.
6. S26 is not merged into the shared tree, which holds the separate sourcing work from Codex (`merge-*-dec27.md`).
