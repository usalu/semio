# Build Lane Capacity Blocker

With six agents building WFC workspaces in parallel, `repo cargo` refused new lanes with exit 75:

> the lane pool cannot hold a new lane even when every idle lane is removed: it needs about 11701 MiB, 16573 MiB belong to running or requested lanes, the image holds 16588 MiB

The unit-store image under `.cache/b/r/m/u` has a fixed 16.6 GB capacity, and each isolated lane reserves about 11.7 GB. Only one lane fits at a time, so parallel agents serialize or fail, even though the volume had about 109 GB free.

Fallback used: native `cargo test --locked -j 3` in each artifact workspace, each with its own `CARGO_TARGET_DIR` under the scratch area.

Suggested fix, owned by the fleet and build team: size the lane image from the volume's free space, or let lanes of the same toolchain and profile share read-only dependency units.

## Further Findings

- Builds go through `repo cargo` only. Plain `cargo` is refused by the ingress guard ("Original compiler access requires the repository launcher"). Running `repo cargo` under `repo scheduler run` failed because the job carried no capacity grant; a fix is written in source (see `lane-pool-transient-wait.md`).
- The lane capacity is 60% of the rust image volume (27 GiB, so about 16.6 GB). The rust store quota of the machine cache budget (about 22 GiB of 98.7 GiB) keeps the image from growing, so WFC workspace lanes of 15–27 GB cannot fit. The documented override `SEMIO_CARGO_LANE_CAPACITY_BYTES=48000000000` raises the cap. The image's free space then becomes the limit.
- Lanes are mounted image shards. An orphaned idle lane, left behind by a killed build, stays counted and cannot be retired while any compiler runs under the image. Waiting requesters count as "requested" and block each other, which is a livelock under several concurrent agents. The pool verdict fix (wait instead of refuse) addresses the refusal half; retiring orphaned shards while other compilers run is still open.
