# Files the sync set back to an old version

On 2026-12-11 at 20:15 to 20:18 machine g1-m05 published a tree that still had the state of an old commit. This Mac applied its staffage part on 2026-12-13 at 03:00, without keeping the replaced files in `.cache/f/lost`.

## Staffage

- 20 test descriptions (`🥒️.feature`) lost their capability, oracle, comparison, id, level and mode tags: tied-canopy, two-foot-stance, front-projection, member-solid, lateral-spread, axial-twist, centre-of-pressure, visible-feature, hydronic-coupling, export-performance, dimension-clearance, pdf-reopen, vapour-pressure, rigid-trees-3d, cantilever, blackbody-exchange, parcel-jet, path-flattening, physical-invariance, condensation. Restored from the shared store by checksum (versions of 2026-12-11 04:13 to 08:08).
- `🔨️modules/📤️export/📐️dxf/🟦️.ts` had lost the text rotation (group code 50), `🎯️targets/⚛️react/🧪️tests/⭐️collections-favorites/🟦️.tsx` the test of `fitGround`. Both restored.
- The other staffage files that equal the last commit were compared with their former version: the live version is the newer one.

## Other areas, not repaired

The same check finds files outside staffage that equal the last commit although another version existed. Whether the live or the former version is right was not judged; the owners have to decide. The list is made again by `🧰️sync-guard/wave.py` (path, checksum of the former version, time, machine).

## How to find such files

`🧰️sync-guard/wave.py` reads the journals of the shared store and lists live files that equal the last commit, whose content was sent again after a different version. `git status` does not show them, because they equal the commit.
