# Result H376: landing train A (successor of H352)
Landed: inp-b (1 file land/🔣️.json, rollback stage-h353-land-input-github-20261130T112542-62bc3c).
Not landed:
- H355 p355r+p355s3: live moved, rebase conflicts (rust-change gate, offload, checkout-test client, land/remote): H377 restage.
- H362/s1, H368/h285n: ENOSPC on cas volume during overlay build (twice each); stages fine (h285n rebases clean).
- h360n, s307m, s298n: rebase3 conflicts on live (agent, warden loop, need): H377 restage. x15n rebases clean but depends on chain.
- H372: landed/checked by H374 (RED live typecheck, owner H375). H373, H287, H341, H331/343 wait for H355. Queue items H361/stage, H339, H293, H354, baseline run not reached.
Notes: wave 🗑️generated/ gets swept; my logs MY/H376/log; land tool MY/H376/land1.sh <logdir> <id> <stage...>; MY/H376/cmp.sh <stage> compares a stage to live.
Update 13:50: h285n tried 4x (ENOSPC x3 on the cas volume, 1x ENOENT after the 12:59 overlay cleanup); no further lands. H377's 13:2x restaged warden chain + H355 supersede the H368 paths. Wait for H379 (clone-capable overlays) before any land; one lander only. Land tool MY/H376/land1.sh unchanged (needs a log dir outside the wave folder).
