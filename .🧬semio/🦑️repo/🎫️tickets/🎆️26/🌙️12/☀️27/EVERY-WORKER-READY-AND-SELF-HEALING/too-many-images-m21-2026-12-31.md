# 💿️ Why g1-m21 refuses jobs: 32 disk images are attached (31 December 2026, 05:38)

Looked only; nothing detached or ended. Measured from the machine's own status (05:37:44) and its records; "read" = source on live. The limit of 32 is the figure of remote-exec; I did not find its value myself.

| Images | Count | What |
|---|---|---|
| Build lanes `.cache/b/r/m/u/l/p…` | 19 | each lane of the Rust store has an image of its own on this machine |
| Partitions `l n o p r s t d g` | 9 | ours |
| `~/.l/3f08/x/p` and `p-16c1dec9` | 2 | parent and compiler image of the script tools |
| Task graph copies `n-4e197a…` | 2 | newest write 28 and 30 December; old generations (inferred) |
| Sum | 32 | |

- The five device numbers missing at 05:32 (31 to 39) are five of the lanes; at 05:37 they were mounted. Images attached without a volume: none seen, not excluded.
- The machine reports no orphaned, stopped or dead process and no job of ours. **Who holds a lane is not visible from here.** Most likely they are idle (inferred).
- The lent `unadmitted-run` (160 MB booked, 80 seen) fits the only process of ours in its list: the status display (80 MB). By size, not by number.

## Cause (read)
Idle lane images are retired only when declared capacity or free disk runs short (`🏊️pool/🧩️image/🟦️.ts`). g1-m21 has 83 GiB free, so that never happens, and lanes add up until the limit refuses everything. Its last clean-up (05:36) says "host-free-enough" for the images.

## Cure: `an-idle-lane-lets-its-image-go-stage`, given to lean-builds
Near the limit, idle lanes that nothing holds or claims are detached, the longest unused first, **without deleting their content**; the next build attaches them again. First test: a detached lane comes back without loss. Not checked yet.

## Now
No permitted way found to detach single images from here. A restart of the Mac would clear them; that is a decision of its own.

**Added 05:40:** remote-exec counted 28, 29 and 31 of 32 at 04:13, 04:57 and 05:12: each job brought a new lane. Two conditions from lean-builds: a lane detached on purpose needs a mark, else the clean-up of leaked images could delete it; and the step runs in the worker's regular clean-up, because a full machine refuses every job before it chooses a lane.

**Added 05:50, design change by lean-builds:** detaching while keeping the content does not work, because the lane's own record (`lane.json`) lies inside the image. Once detached, the clean-up of orphans removes the lane, also in the installed native program, and the pool cannot choose it as a warm lane. Decided by the coordinating session: near the limit (24 attached) idle lanes go WHOLE, the longest unused first, only as many as needed. The rule "content kept" above no longer holds. My tests (`an-idle-lane-lets-its-image-go-TESTS-ONLY-stage`) are changed by lean-builds; the 11 cases for the choice of lanes stay.
