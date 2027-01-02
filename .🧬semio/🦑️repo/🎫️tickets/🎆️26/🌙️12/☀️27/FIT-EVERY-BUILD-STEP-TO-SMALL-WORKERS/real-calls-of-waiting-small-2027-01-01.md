# Real calls around step 3 of "waiting small" (1 January 2027, on the hub)

Step 3 was live at 17:42:59. All ten sealed snapshots of the hub carried the new text at 17:47:16. So there are three states: before (10:16), live new with the OLD sealed door (17:43 to 17:45), and all new (from 17:47:16).

| Call | Before | Live new, sealed door old | All new | Goes through the sealed door? |
|---|---|---|---|---|
| `capacity status` | 0 | 0 | 0 | not looked up |
| `--help` | 0 | 0 | 0 | no (0.0 s) |
| `no-such-command` | 1 | 1 | 1 | no (0.0 s) |
| `stage --help`, `land status`, `stage lock` | 0, 0, 0 | 0, 0, 0 | 0, 0, 0 | no (0.0 s) |
| `capacity run -- echo` | 0 | 0 | 0 | **no, native** |
| `cargo … -- metadata` | 0 | 0 | 0 | **no, native** |
| `capacity run` that has to wait | waited in place, 7, once | waited in place, 7, once | waited in place, 7, once | **no, native: 3 small programs, 20 MB** |
| `exec -- echo` that has to wait | not tried | not tried | waited in place, 4 programs, 196 MB; got its room; then I ended it: 130 | **yes** |
| `units plan --for=go` | not tried | not tried | 0, ran to its end | **yes** |
| `cargo … -- check` that has to wait | not tried | not tried | waited in place, 1 program, 41 MB; ended by me: 130 | **no, native** |
| `cargo … -- test` that has to wait | not tried | not tried | the same, 37 MB | **no, native** |

Nothing red. `exec` could not run to its end on the hub: the project graph there lacks a part ("partition image `rust` is missing on this machine"), which the native program reports itself.

## What this shows about the use of it all
`repo cargo` and `repo capacity run` wait inside the native program. They never reach the front door, so the switch does nothing for them. My trials called the door's own text directly and so did not show this; the "before" table of this morning named it as a doubt only for `stage` and `land`.

Of the eight commands in the list, tried or read: `cargo` and `capacity run` are native; `exec` and `units` go through the door; `run`, `run-many`, `affected` and `test` were not tried on the hub.

Waiting calls at 14:48 (74 calls, 19.3 GB): `cargo` 22 calls with 5.3 GB, `command` 26 with 5.1 GB, `graph-plan` 1 with 4.5 GB, `cargo-growth` 1 with 1.2 GB, `run` 1 with 0.6 GB. What the `cargo` calls with 4 to 5 programs (about 245 to 400 MB) hold beside the native program is NOT known, nor how many of the `command` calls are one of the listed commands.
