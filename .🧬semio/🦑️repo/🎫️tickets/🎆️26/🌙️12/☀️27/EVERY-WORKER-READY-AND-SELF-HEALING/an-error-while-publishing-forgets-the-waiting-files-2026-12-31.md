# 🕳️ An error while publishing makes the sync forget its waiting files (31 December, 22:00)

**Answer.** The sync takes the waiting paths out of its list before it publishes them. If publishing ends with an error, nobody puts them back. The files then wait until a full walk finds them.

## Measured (logs of the Macs, saved earlier in the evening)

g1-m18, local time:

| Time | Entry |
|---|---|
| 18:51:26 | round of 218 s, `publish` 205 s |
| 18:53:48 | "A step failed and is retried: NotFound, No such file or directory" |
| 18:53:59 | round of 153 s, of it 143 s in the failed step |
| 18:55:30 | round of 90 s: `publish` 0.1 s, `hot` 79.5 s |
| 18:55:50 on | `publish` 15 to 23 s |

g1-m21 has the same at 19:20:14: `publish` 96 s before, 0.2 s in the round after.

No restart: the sync of g1-m18 runs since 29 December, its file watch since then as well.

## Read

- Source next to the installed program (commit d9a463a0f42), `🔁️replica/🏃️daemon/🦀️.rs` 428 to 430: `std::mem::take(&mut touched)`, then `publish_paths(&list)?`, and only then the rest is put back. An error loses the whole list.
- Live, lines 523 to 529: the same order for at most 256 paths a round. An error loses those.
- Later rounds copy the `hot` list too, which forgets a path after 600 s.

## Inferred

The seven files of g1-m18 were lost from the list at 18:53:48. The `hot` lap copied them once more until about 18:55:28 and then forgot them.

## Not known

Which file was not found, and what happened on g1-m21 at 20:37 (log out of reach).

## Cure (proposal)

Take a path out only when its publishing has ended; on an error put the whole window back and leave out the path that failed, so that one missing file does not stop the others. One test: a window with a file that vanishes between listing and reading.

## g1-m11 (22:55): do not switch its sync on yet

It sent 14 files at 22:38:56 to 22:39:01 before my guard switched it off. They go back on live (decided about 22:50, stage `g1-m11-fourteen-back-stage`). Before `sync-on` those 14 must be protected on that Mac: `~/.local/share/semio/own-texts-secured/g1-m11/PROTECT-THESE-14-BEFORE-SYNC-ON.json`.
