# 🚧️ No component build from a copy of the sources (26 December 2026)

Tried for about two hours, given up. Goal: the sources of the sealed cut 27dbb94da19c plus four small core fixes, built in a plain copy outside the repository.

- The installed `repo` launcher has the live checkout compiled in as its root. It accepts a registry handoff only from inside that checkout. `SEMIO_SOURCE_SNAPSHOT_LIVE_ROOT` is not read by this check.
- A sealed cut is made by the tool from the live checkout, with a receipt naming its origin. Feeding it a patched copy would need a false receipt: not done.
- `repo cargo` alone reaches the source producers and is refused there for the same reason.
- A copied tree carries links into the live dependency stores; without its own setup, packages of the live tree would get in. The publication refused that, rightly.
- Exit code 75 means "try later" and hid the real error for an hour: always read the first error text.

What remains: build from the live checkout, or reinstall the launcher for another root, which is machine-wide and the user's decision.

Kept: `/Users/ueli/semio-draw-backup-2026-12-23/cut-27dbb94da19c` (sources of the cut) and `sources-2b/` (diff of the four fixes). Both clones are removed.

Wish for the tool: a supported way to build a sealed cut plus a named patch list, with a receipt that says exactly that.
