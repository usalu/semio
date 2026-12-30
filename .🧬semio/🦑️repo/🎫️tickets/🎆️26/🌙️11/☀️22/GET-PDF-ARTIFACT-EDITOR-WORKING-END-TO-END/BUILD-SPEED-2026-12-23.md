# ⚡️ Reuse of compiled units in component builds, 23 Dec 2026

## Result

- **Repeating a build on the same source cut now reuses everything.** This is measured.
- **A build after a source change does not yet.** A change needs a new cut at a new path, and almost every unit then gets a new Cargo hash. The goal "a second describe after a one-line change reuses units" is therefore not reached.

| Run | Source cut | Units reused | Units compiled | Build pass |
|---|---|---|---|---|
| describe6 (before the fixes) | `e99ab9ee2425` | 1 restored | 1,443 | not recorded here |
| describe8 (new cut) | `68730fa55cce` | 55 | 1,424 | 7,276 s |
| describe8, its own retry | same | 1,424 | 0 | link refused: memory |
| describe11 | same | 1,424 | 1 (the last link) | 130 s |

describe11 took about 19 minutes in all (18:56 to 19:15, exit 0) and wrote both descriptors with channel 26. Most of that is graph planning and preparation.

## Causes and fixes

1. **Units were evicted right after they were stored.** The host store may only grow while 24 GiB of disk stay free. With less, its cap falls to 1 GiB. describe6 published 1,424 units and 1,462 entries were evicted. A pin against this existed, but no production code called it.
   Fixed: stored and restored units are pinned for their build, but only while at least 18 GiB are free; pinned units yield below 12 GiB. This Mac had about 15 GiB free, so the pins are off at the moment.
2. **A new cut always got an empty build folder.** Fixed: a request takes a free lane of the same components, also from another cut, and rewrites the recorded paths.
3. **The storage gate charged for units that already existed.** Fixed in one file (`💾️storage-gate/🟦️.ts`).
4. **Open: Cargo's hashes change with the cut's path.** describe8 created 1,370 new unit folders beside the old ones. Likely cause, not confirmed: the workspace is `🌎️hub`, so crates outside it enter the hash with their full path. Design: `STABLE-UNIT-PATHS-2026-12-23.md`. It must be changed first, because it uses one path per lane.

Source checks were not weakened: Cargo still compares the checksum of every recorded file, now with the file of the new cut.

**Correction:** earlier versions said that 1,406 of 1,425 units would stay valid in a new cut. That compared file contents only and missed the changed hashes.

## Memory

- The last link of `semio-hub-stdio-component` failed repeatedly in describe8 because its memory request was refused.
- It passed at once with `repo capacity run --memory=4800 -- repo components describe …`: the extra memory is then lent from inside the outer grant.
- The memory warden can book the inner build a second time: `WARDEN-DOUBLE-CLAIM-2026-12-23.md` (patch, not applied).

## Tests

- Rebase with real Cargo: 9 pass, also for an edit with equal size and time stamp. All its crates lie inside the workspace, so it does not show cause 4.
- Storage gate: 64 pass, 2 fail, also without the change.
- Suites for pins, eviction, lanes and pool pass. Three store tests fail in both versions.
- `image/birth-reclaim` and `placement/birth-reclaim` still fail, also without the changes; this is a real defect.
- No full type check was run.

## Open

- Stable path, first with a failing test: workspace in a subfolder, a crate beside it, two cuts.
- Reclaim of unit hashes reads them in the wrong byte order (`🗑️unit-hashes/🦀️.rs`), so needed units can be removed.
- Read-only commands can start a promotion; `SEMIO_REPO_SEAL=promote repo` without a command prints help and exits 0.
- "at most 15 min" is announced, but the wait for memory ends after 120 s.
- Fleet: the fixes are written but not compiled, and no remote compile was possible (`FLEET-COMMANDS-2026-12-23.md`).
