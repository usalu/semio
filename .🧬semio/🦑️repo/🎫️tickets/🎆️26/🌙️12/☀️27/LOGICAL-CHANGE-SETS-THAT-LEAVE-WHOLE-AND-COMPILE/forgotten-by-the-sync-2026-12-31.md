# 🫥️ New files that a machine's sync tried to send once and then forgot, 31 December 2026

Read from g1-m18 and the hub's store at 21:01. Rule of the coordinating session (20:31): for a file that live's code names, directly or through another new file of the same set, a copy in the store with exactly the present bytes shows that the machine wanted to send it, however old the copy is. All other conditions of the relief stay.

The paths without a folder lie in raster's `🚪️io/🏭️format-bridges/🥞️psd/`.

## Forgotten by the sync (7)

| File | Sum | Last written on g1-m18 | Copy in the store of |
|---|---|---|---|
| `🌳️layers/🔣️.txt` | 02a1e11faff1 | 18:31:49 | 18:50:51 |
| `📥️source/🧪️tests.rs` | 0244758d68e1 | 18:38:22 | 18:50:56 |
| `sd/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🗜️compression/🧵️inflater/🦀️.rs` | 34b30640fab6 | 18:30:13 | 18:51:04 |
| `📋️admission/🧪️tests.rs` | 2f190762807e | 18:44:13 | 18:55:15 |
| `🧾️transaction/🔣️names.txt` | e321af1c5d25 | 18:42:36 | 18:55:18 |
| `🧾️transaction/🖼️decode/🔣️pages.txt` | 274ee87dd27a | 18:51:08 | 18:55:18 |
| `🧾️transaction/🧪️tests.rs` | 79e9f1977ef3 | 18:44:06 | 18:55:20 |

## Still copied again in every round (8)

| File | Sum | Last written | Last copy |
|---|---|---|---|
| `🌳️layers/🦀️.rs` | a0f07364e160 | 20:56:42 | 21:00:58 |
| `🌳️layers/🧪️tests.rs` | 54520e190edc | 20:59:36 | 21:00:58 |
| `📋️admission/🦀️.rs` | 42480558085b | 19:27:25 | 21:00:58 |
| `📤️export/🧱️stream/🦀️.rs` | 6dec4b7bebb0 | 20:16:57 | 21:00:58 |
| `📥️source/🦀️.rs` | 05a7da890e32 | 19:02:47 | 21:00:58 |
| `🧾️transaction/🖼️decode/🦀️.rs` | 786a31f9aa78 | 19:07:59 | 21:00:59 |
| `🧾️transaction/🖼️decode/🧪️tests.rs` | a67c50b0aec0 | 18:57:39 | 21:00:59 |
| `🧾️transaction/🦀️.rs` | 836365d6331e | 19:04:03 | 21:00:59 |

None of them is named in g1-m18's published lists (conflicts, refusals; read 20:37). Whether the machine keeps another list that it does not publish is not known.

## What this asks of the trial of the new sync program

Case for `first_start` and the long tests: ten new files wait for git's answer; the sync's process ends or its file watch is set up anew after the first copy; an hour passes without a change to the files. **Expected: all ten are still offered.** The example are the files of the first table: copied once at the time shown and never again, while files written later on the same machine were copied in every round. Why the installed program forgets them is not known. One trace: every forgotten file was last written by 18:51:08 and last copied by 18:55:20, every file still offered was written at 18:57:39 or later. So something ended the first attempt between 18:55:20 and 18:57:39; g1-m18's own log of these two minutes would show it.

Not the same thing: energy's `🛂️guard/🚪️bay` and `🚪️construction` on g1-m15 have no copy in the store at all (read 20:29), so nothing shows that the sync ever tried them.
