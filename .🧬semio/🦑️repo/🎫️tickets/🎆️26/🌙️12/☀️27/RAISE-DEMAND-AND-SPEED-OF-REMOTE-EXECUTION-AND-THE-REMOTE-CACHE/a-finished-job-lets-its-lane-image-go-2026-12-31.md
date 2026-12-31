# 🍃️ A finished job lets its lane image go

**WITHDRAWN 31 December, 05:46: `images-of-gone-lanes-are-let-go` of lean-builds repairs the same cause. Not to be landed.**

Stage `a-finished-job-lets-its-lane-image-go-stage`, 6 files, sum b50ec40d…, after `lent-work-runs-behind-the-machines-own-stage`. No native input (stage-reach: clean). **Nothing has run yet**; tests queued.

## The fault (read in the code)
- `cargo carried` always builds in a fresh lane. When the job ends, the native front empties that lane (`🛤️session/🦀️.rs:348`, `remove_lane`), but a lane with an image of its own keeps the image attached, because a mount point cannot be removed.
- `retireIdleLaneImagesV1` (`🏊️pool/🧩️image/🟦️.ts:241`) exists for exactly these images and has tests, but **nothing calls it**.
- So every carried job leaves one attached image. At 32 the machine refuses every job (g1-m21, 31 December, 05:25:58: 32 attached, 19 of them lanes).

## The repair
- The worker calls it in its maintenance pass: every 30 s at most, also while it has no job and refuses all of them, and once at its start.
- Taken is only a lane without a lane record, neither claimed nor live, and with no process holding its volume. A lane with content is never touched, so no warm cache is lost.
- After the landing g1-m21 should come back by itself, IF its 19 lanes are such emptied ones. That is inferred, not seen.

## Not covered
- Lanes that still have content (builds of the checkout): `an-idle-lane-lets-its-image-go` of lean-builds.
- Lanes of working copies below `~/.l`.
- A test that the idle worker's heartbeat triggers the pass; to be seen after the landing.
- The second case of a carried job that was killed outright: its lane keeps its record and falls to lean-builds' stage.

## Tests
`🏊️pool/🧩️image/🧪️tests`, `👷️worker/🧪️tests/🧹️maintenance`, `👷️worker/🧪️tests`, `🛰️sidecar/🧪️tests`, on the five stages together. Red on live: the image held by a process is retired as well; the pass has no step `lanes`.
