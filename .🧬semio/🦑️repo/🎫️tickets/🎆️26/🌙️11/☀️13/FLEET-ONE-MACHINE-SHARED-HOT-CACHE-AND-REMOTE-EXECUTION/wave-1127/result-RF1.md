# RF1: GP1a refusal in B170631 (workspace admissions test)

## Cause
- The failing assertion (`🗂️workspaces/🦀️cargo/🧪️tests/🟦️.ts`, "current physical workspace admissions ... independent native documents") is not caused by GP1a's code. Reproduced in stage GP1a (`repo stage test .../GP1/a -- <file>`: 17 pass, 2 fail) and the same failure is listed for WD3a and OV2a in B170631.
- Every land overlay (`~/.l/3f08/st-*`, `~/.l-H403/o/3f08/*`) holds `🎓️teaching/🛂️proctor/📦️packages/🦀️rust/` with only `📋️project.json`. `landManifestFoldersV1` copies, for folders outside the cloned roots, the top-folder manifests and the owner-registry manifests; the registry names `project.json` for that package (its siblings name `Cargo.toml`), so its `Cargo.toml` is never copied. `cargoWorkspaceMembers` then misses that member while the native document lists it.
- The test is green on live (file present) and is only selected by stages touching the cargo workspaces file, so it never ran in an overlay before GP1a.
- The other failure in the file (publication parse count 5 > 4) is the baseline red from GP1c, identical without GP1a.

## Fix
- Already authored as stage GP1d (`landCargoMembersV1`: the overlay of a folder outside the cloned roots also holds every member `Cargo.toml` its workspace names). `repo stage test .../GP1/d` passed (2 tests, 341.7 s). It must land BEFORE GP1a, because the overlay builder is live code.
- GP1d precheck was chain-conflict overlay@TP1e only because GP1d sat after TP1e in the queue; at the head it is OK and TP1e stays OK behind it.
- Queue: GP1d, GP1a (after GP1d), WD3a, TH2a, TH3a at the head (TP1c was not queued; head.py skipped it). Precheck: GP1d OK, GP1a OK, TP1e OK.
- GP1a stage unchanged (its 5 files are sound; bases still current).
- WD3a/OV2a hit the same test and will pass once GP1d is live.
