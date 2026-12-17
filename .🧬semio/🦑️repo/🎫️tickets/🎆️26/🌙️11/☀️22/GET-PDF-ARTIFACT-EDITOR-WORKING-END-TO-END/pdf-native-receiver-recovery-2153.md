# Unpublished Native Receiver Recovery

13 December 2026, 21:53 UTC

Both the dependency sync and the local-only managed installation refused the same unpublished native receiver. The old receiver was a plain directory with no disk image and no open handles in the immediate pre-move check. It held Cargo data, compilation data and telemetry. I moved it intact on the same filesystem from `/Users/ueli/Documents/semio/.cache/b/r` to `/Users/ueli/Documents/semio/.cache/b/r.unpublished-2153` and verified that each top-level inode and the profile guard digest were preserved. No file was deleted. The distinct carry stash remained in place and contains the missing crate version.

Source inodes: `{".": 208735679, "m/build-telemetry": 208742574, "m/cargo": 208735831, "m/profile-guard.json": 208759104, "m/timing": 208735681, "m/u": 208739937}`

Profile guard SHA-256: `4d8710ec6ce04eb0fc67c9573f0b19aff36403c366c1d7788d00e46006132ab1`

The fleet-waiting install was cancelled through its owned run so the 30-minute fleet claim did not delay local work. The native-only trial before recovery and dependency sync both failed safely on the malformed receiver. Post-recovery managed installation `20261213T215334873Z-83944-dun0pn` is running and already has a capacity grant. The queued Cargo probe requires a new activated generation. The retained preview returned HTTP 200 after the move.

The carry stash is distinct and contains a declared subset of prior cache paths. It was never treated as a full backup. The complete quarantined receiver remains intact. Guarded stage audit `20261213T215431786Z-85869-k99g8g` matched all 30 original staged files and all 11 declaration candidate files, with no changed shared preimages among 25 existing paths and no conflicts on 16 new paths. At 21:55 UTC the install and queued probe had live processes, and the installer had reused its sealed candidate snapshot. A newly mounted receiver and new launcher activation remain unverified.

At 21:56 UTC the new receiver had both `fixed.dmg` and `image.json`, with its `m` directory mounted. The mounted registry index contained pin-project-lite 0.2.19. Recovery check `20261213T215617857Z-91714-t4zi4l` also confirmed the managed launcher build and dependent Cargo probe were both active. The new launcher has yet to activate and the PDF Wasm build has yet to run.
## December 16 cache reclamation

The PDF component build waited for host disk space after publishing the native transpiler. The quarantined receiver was still a plain directory and the checks found no mount, open handle or live lease using it. The managed cache collector planned zero eligible removals, including with an explicit reclamation target. I removed only the quarantined receiver's generated `m/u` compiler cache through a repository-managed tool invocation. The Cargo directory, telemetry, profile guard, timing data and existing recovery records remain. Free space rose to 31.4 GiB, and the active PDF build created its new Cargo lane and continued. The cleanup receipt was `20261216T015917342Z-70599-56t5zm`.
