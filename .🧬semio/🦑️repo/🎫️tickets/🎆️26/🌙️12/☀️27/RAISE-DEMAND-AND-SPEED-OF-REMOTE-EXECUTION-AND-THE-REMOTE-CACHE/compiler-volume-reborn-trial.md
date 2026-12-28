# 🧪️ Trial: one compiler volume born again

For the main session and the person at the machine. Only with the main session's word; only after `compiler-volume-reborn-when-idle-stage` has landed. It gives one machine's compiler cache away.

## Does g1-m18 fit? No, not with 12 GiB free

The rebirth goes ahead only if **free + size of the old volume file − copies ≥ floor + 1 GiB (birth) + copies + 4 GiB margin**. The floor is 10 % of the disk, at least 16 and at most 32 GiB. Copies are about 0.2 GiB with published programs (0.03 without).

| Mac disk | floor | the old `fixed.dmg` would have to occupy, with 12 GiB free |
|---|---|---|
| up to 160 GiB | 16 GiB | 9.5 GiB |
| 228 GiB (256 GB) | 23 GiB | 16 GiB |
| 460 GiB or more | 32 GiB | 25 GiB |

An old volume holds at most about 11.5 GiB. So on a 256 GB or larger Mac the rebirth refuses (`no room`). On a smaller disk it could start, but the new, larger volume would fill the disk as it warms up. **First free about 20 GiB on g1-m18, or take another machine.** Candidate rule: host free ≥ 28 GiB and an old volume below plan. (Disk sizes of the workers are not measured here.)

## Decide before

1. **Published programs.** `repo` and `repo-dispatch` lie in `published/`. Without the main session's word to carry them (`"published"` in `Rebirth.carried`) the trial does nothing on such a machine. Do **not** use `SEMIO_COMPILER_CHILD_REBIRTH=waiting` there: it removes them.
2. Put the machine's fleet origin into `Rebirth.automaticOrigins` (one line, landed).

## Figures, before and after

Note each in one file: `df -h /` (free), size of `fixed.dmg` on disk (`du -h`), `image.json` (planned and born size), files and total bytes below `cargo/home/bin`, `components/build-telemetry` and `published/`, `shasum -a 256` of every file below `published/`, and the minutes of one named build (cold afterwards). After: the same, and the digests must be equal.

## Run

No other build on the machine; close what uses the compiler volume. Start any compiler command once, in a terminal that stays open.

## Break off

- A line naming an open program, an undeclared name, no room, or published programs not carried: nothing has happened. Stop and report the line.
- Before the line `is removed now`: Ctrl-C is safe; the volume stays as it was.
- After that line: **do not cancel.** If it was cancelled or the machine stopped, run the same command again; it brings the copies back.
- A line `Something newer lies there` or `differs from its record`: change nothing; report the path of the copy it names.

## Undo

The old volume cannot be brought back, and its compiler cache is gone. What is carried can always be recovered from `<checkout>/.cache/compiler-rebirth/<id>/copy-*` as long as that folder exists. To stop further automatic attempts set `SEMIO_COMPILER_CHILD_REBIRTH=off`.
