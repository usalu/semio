# 💽️ The disk notice in the menu bar app

1 January 2027. Source with a test, on the coordinating session's order. **Not landed, not installed, not built for release.** Stage: `~/.local/share/semio/a-full-disk-is-told-in-the-menu-bar-stage`.

## What the person sees
- Beside the symbol in the menu bar: the free space, for example "1.9 GB". Only while the disk is nearly full.
- A small window at the top right, above the others, which does not take the keyboard away: how much is free, "Save your work and pause large builds", and the command `repo cache gc --dry-run` to copy. German and English.
- It asks macOS for no permission. A real macOS notification would open a permission window, and nobody answers that for somebody else.

## When
| | Limit |
|---|---|
| Almost full | below 2 GiB, for one minute |
| Falls fast | below 4 GiB and empty within ten minutes at the speed of the last ten, for one minute |
| Again | after one hour, and once at once below 1 GiB |
| Over | from 5 GiB on |

It measures the disk of its own Mac every 30 seconds. It needs neither the store nor the hub.

## Why these limits
Replayed on the Macs' published minute values (the newest 24 hours each, which for some lie days back):
- g1-m03: 7 notices in 46 hours. A plain limit of 5 GiB would have rung 33 times.
- g1-m02 1, g1-m20 1, g1-m05 4, g1-m04 17 within 3.5 days (its disk was full, 0.0 GiB).
- All other Macs: none.
Today's fast falls on m02, m08 and m20 are not in it: those Macs' rings end this morning.

## What is not right yet
- **The command does not show everything.** Finished builds, the largest part on several Macs today, are not collected by `repo cache gc` (`what-the-collector-does-not-take-2026-12-31.md`).
- The window was drawn into a picture in German and English and looked at in German. In a real menu bar nobody has seen it yet, nor tried the button and the repetition there.
- The official test run is waiting in the line; until then only my own run of the app's self-test in both languages counts.
- The app is set up on no fleet Mac by itself while `holds.json` holds it (`what-holds-the-menu-bar-app-2027-01-01.md`).
- Landing it changes the sum of the app; where it is installed, it is then built anew.

## Checks
- Twelve shared cases, run by the app itself in both languages and by an independent Python program.
- The test also changes a limit and an expected result, and demands that the app notices both.
