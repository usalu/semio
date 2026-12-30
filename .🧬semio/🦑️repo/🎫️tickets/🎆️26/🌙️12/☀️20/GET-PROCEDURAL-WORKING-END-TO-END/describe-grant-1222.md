# 🧾️ Why the describe step of the component build waits for grant growth

## Seen
- `🗑️generated/old-build-logs/1707/g3d-build.log.describe.1`: 86 × `got no grant growth within 1 min`, each unit about 1308 MB (up to 1600 MB), grant 768 MB.
- The same log: `[capacity] admitted command: 1 job(s), 768 MB reserved` for `repo ./📜️script.ts components describe …` (started by `start-build.sh`).

## Where the grant comes from
- Capacity operation `command` in `…/🏗️build/🔣️policy.json` `hostCapacity.operations`: fixed 2048 MB.
- The 768 MB is below it. `~/Library/Caches/semio/host-capacity/estimates.json` has one class `command` that mixes every unlabelled script command (16 samples, 449 to 4609 basis points of 2048 MB), so the learned estimate most likely shrank the request (not traced through the code).
- Aside: `classification` has `^(?:…|component)(?:-|$)` for kind `build`; the verb here is `components`, which does not match. Not verified that this classification applies to a script command.

## Proposal (nothing changed)
1. Now, no policy change: in `start-build.sh` run the describe line under `repo capacity run --memory=2048 --cpu=3 -- …`. Nested `repo` commands inherit that grant; the preparation steps already use this option. 2048 MB is the `build` kind of the same policy and lies above the largest unit estimate seen (1600 MB). 4096 MB would likely not be admitted on this host (about 2.8 GB spare when the step started).
2. Lasting: give a compile-bearing script command its own estimate class (or label) so that small script runs do not shrink its grant.
3. The overestimate itself (old Rust counter) is repaired by the new repo binary.
