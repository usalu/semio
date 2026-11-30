not ready: typecheck and tests not yet run on a worker (all four proof slots taken since 16:02); stages built, gate check pending (train). Continues H92 (H131/H199/H212), H191/H228 (H176), H116/H119.

# Result H272: file-first test loop restaged on live (W9, W24, W12, W21)

SP=/private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad ; scripts T/🧰️scripts/H272 (chain-merge.py = true three-way chain merge with base found by hash in earlier stage trees, rollback points and git; resolve1.py = the five conflict regions; fgate.sh/fleet-gate.ts = worker gate through the production port).

## Stages (land in this order)
1. /private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H272/stage-1 (38 files): H92 (affected-test selection from the import graph, per-ticket build lease, land tests gate adds affected tests) + H191 stage-2 (file-first door: `repo test <path>...`) + H228 stage-1 (declared runner by rules, no row per file, Python oracle). Supersedes H176 s1/s2, H191 s1/s2, H199 stage-H92/stage-2, H212 stage-H92/stage-2/stage-1, H228 stage-1/stage-H92/stage-2. H228/stage-H205 and H203 s2 are already live (09:45) and dropped.
2. /private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H272/stage-observed (259 files): H116 + H119 stage-H119-clean (observed-something law, offender fixes, 219 bim manifests test=false). Independent of 1. NOT staged: H116b (bunfig preload): H119 census shows 537 red files, arm it only after a clean repeat census.

## Conflicts resolved by hand (live moved since 08:00: H232 gate-needs, H227, H242)
- land gates: live `remove/sleep` ports kept, `affected` port is the async one of stage-2.
- test-file command: `readCheckoutTestFilePolicyV1(root)` of H232 kept as `rules`, passed to resolve/affected/owners/route.
- run: affected-run keeps cargo counts and the no-tests check of live.
- help fixture: --affected row added, option column re-padded only in the conflict region.
