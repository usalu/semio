# 🧭️ One stable path for source cuts (design, nothing live)

## Problem

A new source cut reuses the build folder, but Cargo gives almost every unit a new hash. describe8 created 1370 new unit folders beside the old ones.

- Seen: the only known difference between describe6 and describe8 is the path, `…/c/e99ab9ee2425/.cache/w/0d5534d5d5` and `…/c/68730fa55cce/.cache/w/c7a4014e9e`.
- Likely cause, to be confirmed by the first test: Cargo hashes the path of a path dependency relative to the workspace root only when it lies below that root. The workspace is `<mirror>/🌎️hub`, so `../🧰️framework/…` and `../✏️s/…` enter the hash with their full path.
- Registry crates keep their hash. That fits the 26 reused units.

## Proposal

The generated workspace mirror moves from `<cut>/.cache/w/<id>` to one fixed place inside the lane, `<lane>/w`. A lane is held by one process at a time, so its mirror can be replaced when the lane is entered.

- Every crate is then reached through the same path in every cut, so the hash stays equal.
- Cargo still reads the files of the new cut through the links and compares their checksums.
- Dep-info records the fixed path, so the rebase has nothing left to rename.

## Order of work

1. Failing real-Cargo test: workspace in a subfolder, one crate inside it, one crate beside it (`../`), two cuts with different cut paths and mirror ids. Expected: an equal cut compiles nothing, an edit compiles only its crate and dependents, and the number of unit folders does not grow.
2. The same test with the fixed mirror path must pass.
3. Adapt what expects the mirror below the cut: `materializeClosedWorkspaceV1` and its holders, `closedCargoWorkspaceSourceV1`, `mutation-source-mirror`, the unit cache frame (`snapshotWorkspaceV1`, `frameRootV1`), and `📦️release`.
4. Path length: the lane path must stay within 256 characters for the longest source.
5. Windows uses junctions; replacing the mirror must work there too.

## Also to correct

- The storage gate credits units of another cut only by name. With fixed paths this is right again; until then its credit is too high after a cut change.
- Unit folders that a running build replaced are not collected while the lane is in use. `superseded-units.py` was a one-time repair.
