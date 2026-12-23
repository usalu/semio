# 🛰️ Build throughput: fleet routes for the build copy (2026-12-23)

## Verdict

One sanctioned route sends rustc work of the copy to fleet workers: `repo cargo` with `SEMIO_OFFLOAD=pin:<origin>`. It is **partial**. Cargo, the unit cache, build scripts and test binaries stay on this Mac, and the run holds a 1472 MB capacity grant (at `--parallelism=4`) from the same queue as `native-cargo.sh`. No run reached `Finished`, so no end-to-end check or test of the copy is proven. No route builds the copy entirely on a worker.

## Command

```sh
sh "$T/fleet-cargo.sh" check -p <crate> --lib
# same as:
SEMIO_OFFLOAD=pin:<origin> repo cargo --store=shared --configuration=prototype --parallelism=4 -- check --manifest-path "$PWD/.cache/native-mcp/src/Cargo.toml" -p <crate> --lib
```

Run it from the live root, never with the copy as working directory (report-H.md). `-C <copy>` is refused: the first Cargo argument must be the verb. `bash -n` passes and one run of the script reached remote compilation; the script was edited afterwards (worker choice) and not rerun.

## Measured (`check -p semio-os-mcp-wire --lib`)

| What | Value |
|---|---|
| Run through the script, warm after an earlier partial run | 27 min, 282 units reported by Cargo, 0 errors, ended from outside (exit 130) |
| Remote compilations in that run | 412 (`offload-run` in `.cache/b/r/m/u/x/offload.jsonl`), more than 10 workers |
| Time per remote compilation | median 5.8 s, 90th percentile 25 s |
| Capacity wait | 0 s in that run; over 4 min and over 10 min in earlier attempts |
| Missing registry crates of the copy | 709, fetched online once by `repo cargo`, despite `--offline` |

It is not faster than a local build as measured. No local baseline of the same crate was taken.

Findings:
- Without the pin, units stayed local and waited for memory grant growth (`proc_macro2` 120 s, cancelled). Offload was declined with `no-idle-machine`.
- With the pin, nearly every unit is first refused by the pinned worker (`round 1: infrastructure on <origin>, pin lifted`; 407 retries for 412 runs, seen with g1-m08 and g1-m21) and then runs on another worker. The pin only serves to force remote placement. The cause of the refusal is not known.
- `semio-os-mcp` was **not** tried.

## Routes that cannot carry the copy (from help and source, not run)

| Route | Why not |
|---|---|
| `repo fleet run … cargo check\|build <workspace>` | runs on the worker's replica; this machine's edits are unpublished and the copy is in `.cache` |
| `repo land check` (ships a changeset to a worker) | at most 512 overlay entries and worker bases must match; the copy differs from the live tree in 3901 files and lacks 75 there |
| `repo stage cargo` | builds in a local overlay of the live tree |
| `repo test-rust`, `repo test-file` | no option for another source tree |
| `repo remote-execution` | runs hermetic Bazel actions; serves as the backend of the offload above |

## Plain Cargo with the `repo` rustc wrapper under `repo capacity run`

Admitted at once with 1024 MB, then refused: "Original compiler ingress requires the repository launcher and authentic enforcing store." Only `repo cargo` works.

## Local resources

- `repo cache gc --dry-run`: 0 files to remove.
- `prune-builds.py --dry-run`: 1516 superseded units, 5.9 GB of 25.7 GB. Not run, because builds were using the folder.
- No stale process was provably from this ticket, so none was ended other than this task's own probes.
- Large consumers that are not ours: the fleet entry process tree (4.6 GB), the Claude app (1.7 to 2.4 GB), one `git` process of the Claude app (3.4 GB at one sample).
- The memory guard cancelled `vite` processes of the copy that ran without a capacity grant: start them with `repo capacity run --`.
- Disk fell from 18.7 to 13 GiB free during the session (all sessions together).

## Side effects

`repo cargo` from the live root reported that the installed `repo` does not match the checkout and started a background reinstall (`~/.local/share/semio/repo/reinstall-run.log`); the attempts seen ended with exit 75.

## What would make it useful

A `repo` operation that runs Cargo on a worker against an uploaded source snapshot, or a small client grant for a run whose units are all remote.
