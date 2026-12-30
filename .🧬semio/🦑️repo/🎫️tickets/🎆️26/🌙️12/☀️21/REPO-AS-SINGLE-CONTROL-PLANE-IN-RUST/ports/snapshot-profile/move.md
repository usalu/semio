# Port: attribute the time of the snapshot advance

Apply from the repo root: `git apply -p1 <this folder>/changes.patch`. Profile phases only, no behaviour change (visible with `SEMIO_REPO_PROFILE=1`): `snapshot.base.workspace-roots`, `.thaw-links`, `.journal`, `.batch`, `.fill-hashes`, `.relist-roots`.

Why: in a warm `repo run` / `repo test-file` the advance takes 6 to 17 s, of which 5 to 11 s belong to no phase. See `../../bun-fallback-inventory.md`. Checked: the file parses; no test run.
