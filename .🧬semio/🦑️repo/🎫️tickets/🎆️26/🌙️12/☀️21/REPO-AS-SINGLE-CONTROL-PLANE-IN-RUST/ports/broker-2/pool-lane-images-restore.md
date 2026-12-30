# Note on pool-lane-images-restore.patch

- State: ready, not applied. Low priority.
- What it adds: lane images again (isolation per lane, space return by retiring an image), new-lane admission against host space, drain spill.
- What it does not add: no measured speed gain. Warm lanes work today without it; a cold/warm comparison has not been run.
- On this machine no image is born while free host space is below the image volume floor (17.5 % of the volume, about 40 GB here). Runs then take a warm lane or build in the home volume at once, with one line, and never wait.
- Idle home lanes move into images only on `--semio-unit-cache relocate --root <dir> --apply` (without `--apply` it only shows the plan, `--back <lane>` removes a lane and its image).
- Before applying: check it against the present tree, run the pool tests (`🏊️pool/**/🧪️tests`), and decide on free disk. The type of `partitions.rust.imageShards` is missing in the budget module (runtime data has it).
