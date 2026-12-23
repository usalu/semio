# 💽️ Disk plan for the Hub acceptance, 2026-12-23

Result: the trusted catalogue needs about 3-5 GB of room at its peak, not 15-25 GB. It already works in stages with collection in between; no code change.

## Evidence (reading of `~/.rb/pg`, sizes by `du`)

- `dev hub` builds every selected package with generation `fresh`. `🧩️component-pass/🟦️.ts` (finally block) deletes that generation's target and build folders after each component, also after a failure. Packages run one after the other, so one component's folders exist at a time.
- A whole release lane of the remodel component is 3.1 GB (three lanes, same size). A descriptor emitter lane is 1.0-1.4 GB. The recorded peak of an earlier `semio-hub` lane is 6.9 GB (`u/lane.peaks`).
- The source snapshot is 2.3 GB; a changed `pg` makes a new one.

## Reuse of release units

Lanes under `state/b/r/m/u/l` are reused warm by `components describe` for the same crate set. The fresh catalogue generation does not take them. It can only hit the host object store `~/.cache/semio/cas`, whose cap is 1 GiB below about 41 GiB of free disk (767 MB now). So the catalogue compiles mostly cold. Timestamps of the last remodel lane: 44 min; its emitter lane: 22 min.

## Order and room

| Step | Extra room | Before it |
| --- | --- | --- |
| hub laws | fills the test target `T/🗑️generated/b` from zero (the recut build emptied it; 15 GB free when this was written) | nothing |
| describe `space` | up to 3 GB | collect superseded remodel lanes p84cfd9, p21aff6 and emitter lanes q4e94b2, q8de37c (exact-lane operator, only if its `plan` says `eligible`) |
| release `os-hub` | up to 7 GB + snapshot 2.3 GB | empty `T/🗑️generated/b/debug` again (ticket-owned test target, as `🐍️recut-build.sh` does), laws green first |
| catalogue `space`, then `remodel` | 3-5 GB each, freed in between | collect the finished `space` lane |

Never below 6 GB at a start; stop at 3 GB. `/Volumes/SemioBuild/cut-state` stays untouched.
