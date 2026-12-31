# 🤫️ What keeps the silent machines silent, and what would make them send (31 December, 00:42)

**Rule: whoever repairs the last of the files below must first have the list of unsent files, or the new sync program with that list, in place on the silent machines.** They hold thousands of unsent files each (table in `sync-speed-for-the-user-2026-12-30.md`).

## The self-check of the shared worktree
Run with `selfCheckV1` in a closed scratch copy (no network, no writes outside it), with live's text and with `set-gate-3-stage`. Both times all modules load (152 on live, 156 with the stage), then it stops at the first fault:

> 🔁️replica/🩹️pending-restores/🧬️schema/🔣️.json: schema without definitions

Behind it seven text files wait with "languages must be a non-empty list of names", because they are flat and not `{languages, messages}`:
`🧩️change-group/` itself, its `⚖️settle`, `🛬️arrival`, `🪦️lost-lines`, `📮️courier`, `🧰️tool-check`, and `🧩️not-live`.
Only when all eight are in order does the check pass this part. The boot test of the command `replica self-check` comes after it and was not run.

`apply-stage.py` protects six of the eight. `🛬️arrival/📖️texts/` and `📮️courier/📖️texts/` are missing from its list.

## Why eight machines only receive
g1-m01, m02, m06, m11, m12, m17, m20 and m22 attest `publishGround: unsealed` (00:35). m13 does too, but has not reported for five days.
- The daemon looks for the seal of its own program in the store. The seal of the workers' program (`fb1d489b`, snapshot `e13d499a`, 21 December) IS there.
- The workers' program looks only once, at its start. The look every 60 seconds came into the source on 22 December; the program does not have it (checked in the file: the text for it is absent).
- So the text files are not the reason for "unsealed". They are what prevents the restart.

## What makes one of them send
1. **A restart at which the store can be read**, whoever causes it: a passed self-check (admitted code, check passed, restart, by reading `🩺️attester/🦀️.rs`), a reboot, the healer, the watchdog. It is not certain each time: m06 and m20 stayed silent after restarts on 29 December.
2. **Any newer sync program**, even without a restart afterwards: it has the look every 60 seconds and finds its seal. Stage A brings its own list and holds what lay unsent; a program without the list does not.
