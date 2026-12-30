# Why 14 or 15 of 17 workers are not compatible (read only, 23 Dec 03:05 to 03:17)

## Condition
"compatible" = not tried or avoided, not the requester, offers every required platform property, and serves the action.

Toolchain, target, OS, arch, linker and offload format are identical on all 17 workers. SDK differs only on m17 (27.2).
The difference is `semio-serving=recovery`, set on 14 workers: m01 m02 m08 m11 m13 m14 m15 m16 m17 m18 m20 m21 m22 server.
The 3 without it are m06 m07 m10, the "3 compatible". "2 compatible" means one of the three was additionally excluded (avoided or held).
"0 eligible" is separate: the compatible ones have no headroom (memory, queue) at that moment.

## Why a recovery-only worker refuses a compile unit
- Committed rule (HEAD, `scheduler/placement` `placementServesV1`): a recovery worker takes recovery operations only, so no compile unit.
- Working tree (changed 23 Dec 00:59, not committed): a compile unit is hermetic and stays placeable.
- Inference from the counts: the running scheduler still applies the committed rule. I did not read the server.

## Why those workers are recovery-only (`repo fleet status --section=workers`, last recorded state)
| worker | record |
|---|---|
| m02 m17 m22 | stage held: macOS grant of the machine not settled |
| m13 m15 m21 | stage held: macOS grant |
| m08 m18 | frozen release Cargo preflight failed |
| m14 | semio-framework-repo-cache-custody does not compile |
| m16 | dependencies image needs 27890 MiB, volume has 19040 MiB |
| m20 | live tree not promoted, no green generation |
| m01 | replica catching up (old record) |
| m11 server | no fault recorded |

The faults are the last recorded ones and may be older than the current state.

## Is it all the held publication?
No. It is two layers.
1. The scheduler rule: publishing the placement fix makes all 14 usable for compile units at once. This is the held publication.
2. The recovery state itself: holds (macOS grant, 6 to 7 machines) and individual promotion failures. Publication alone does not remove these.

## Decision for the user
Publish (or deploy to the scheduler) the placement fix, and settle the macOS grants in the holds file.
