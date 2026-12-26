# 🖌️ Why strokes are not saved (geometry, 2026-12-24, by reading `/private/tmp/l2n`, not run)

- `SCRUB_GESTURE_ARG = "gesture"` and `SCRUB_COMMIT_ARG = "commit"` are framework-reserved arguments of continuous controls (`🛠️tool-machine/🫧️scrub`).
- `🔌️plugin/🧵️instance/🧾️typed-operations/📥️staging/⌨️typing/🏷️tag` tags any action whose args carry a non-empty `gesture` as scrub: `abort` → abort, `commit: true` → commit, **otherwise tick**.
- Raster's `paintStroke` sends `gesture` with `phase`, never `commit`. So every stroke, streamed or not, is a tick: `OriginalPressSettlement` moves the mutation into the window's open scrub and gets `Open`, so it hands nothing back. The next press aborts it (`captureLost`).
- Mounted tests dispatch typed commands without action args, so no tag is made.
- Page check: `commit: true` added to the payload, or `gesture` removed, should make it commit.
- Fix proposal: raster's press argument gets an unreserved name (TS payload, command field, fixtures), and one mounted law dispatches through the action with its arguments.
- The settlement law on the tool-machine crate was not written: the cause is above it.
