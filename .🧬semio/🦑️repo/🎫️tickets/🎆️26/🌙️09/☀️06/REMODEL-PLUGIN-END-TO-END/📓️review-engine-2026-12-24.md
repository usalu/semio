# 🔎️ Review of the staged engine tree (`~/.rb/work/engine/new`), 2026-12-24

By reading only; nothing compiled. Paths relative to `✳️any/✏️editor`. 1–9 were checked against the source by the reviewer, 10–11 are suspected.

| # | Severity | Where | Problem | Fix |
|---|---|---|---|---|
| 1 | critical | `⚙️engine/🏭️reconstruction/🧷️capture-priors/🦀️.rs:263-283` | `SimilaritySearch` needs 6 points (`MIN_MERGE_POINTS`), so 3–5 posed cameras never align and 2 never reach it, yet fixed poses are written into the normalized model: cameras and points in different frames. Geo priors with under 6 cameras are ignored | fit `umeyama` directly for 3–5 cameras, use a rotation prior for 2 or collinear centres, overwrite fixed poses only after a successful alignment |
| 2 | high | `🧊️dense-and-meshing-stages/🦀️.rs:335` | measured depth in metres is used with scale 1.0 although the model may still be normalized | keep an optional world-to-reconstruction scale, fall back to `measured_scale`, use stereo when there is none |
| 3 | high | `🔬️sparse-stages/🦀️.rs:1094`, `📸️sfm/🪜️camera-solver/🦀️.rs:583-594` | only the first known camera is fixed in bundle adjustment, the rest are written back without re-triangulation; repair may remove a given camera | with known cameras: fix all frames, skip repair and normalization |
| 4 | high | `🧵️reconstruction-session/🏃️run-job/🦀️.rs:526,558-569` | `fault_capture` and `finish()` miss the replay clamp, so a resumed run can fail without a reason | clamp `replay_to` there too |
| 5 | medium | `🪜️camera-solver/🦀️.rs:449-453`, run-job 335/340 | camera counter counts re-resected cameras twice and never goes down | derive it from `view.cameras.len()` |
| 6 | medium | `🪜️camera-solver/🦀️.rs:511-512`, run-job 346 | points of the kept model are published and counted twice after a merge | publish only new tracks |
| 7 | medium | `🪜️camera-solver/🦀️.rs:400-402` | partial models ignore the primary's cameras against `max_cameras` | add `primary.cameras.len()` |
| 8 | medium | run-job 669 | capture advice hides internal failures below 12 photos | diagnosis only for capture failures |
| 9 | low | run-job 407 | refused priors dropped silently, one bad part drops all | drop only the bad part and record a warning |
| 10 | suspected | capture-priors 202-228, 290-299; `🧷️frame-priors/🦀️.rs:123-124` | whole-picture loops, unbounded scale estimate and depth decoding in one turn; depth maps kept without a cap | row cursors, sampling, cap |
| 11 | suspected | capture-priors | `rotation_sigma_deg` unused, refinable poses neither seed nor constrain | implement or correct the note |
