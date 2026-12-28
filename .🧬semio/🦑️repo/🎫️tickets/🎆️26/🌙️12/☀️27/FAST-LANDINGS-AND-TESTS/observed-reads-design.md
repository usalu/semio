# 👁️ Keeping test verdicts by observed reads (design, 27 December 2026)

## Why

A recheck knows the inputs of a test file only by reading its sources (`🧾️unlisted`). In landing 5a7-2, 22 of 25 test files count as "may read anything" (a source in the closure computes a path or starts a program; 438 such sources in the largest closure), so every live change makes them stale. Live changes from 00:45 to 04:45 touched the static imports of 13 of the 25. Listing every computed read by hand is hopeless; observing the reads is not.

## What the file system tells (measured on this Mac, APFS)

| Action on a file whose access time lies before its modification time | Trace |
|---|---|
| read, mmap, copy, `bun` run | access time moves (first read only) |
| listing of a folder | access time of the folder moves |
| stat, lookup of a name, lookup of a missing name | none |
| clone (`cp -c`, `clonefile`) | none on the access time |
| access through a symbolic link | none on the link |

An overlay has about 66,700 files and 48,800 folders below `🧰️framework`. One pass of `lstat` over the known paths: 4 s CPU, 33 s wall at load 66.

## Evidence of one test run

Arm (access time 0, modification time kept) before, collect after: `files` (read), `folders` (listed), always united with the static closure and the listed data of `landTestInputsV1` without the `**`. Another gate that reads the same overlay at the same time only adds reads: conservative. After a collection only the touched paths are armed again.

## When a kept verdict is allowed

The run passed without any excuse (no live red, no retry, no expired or unverified row, at least one test), and for the state now against the state then:

1. every read file has the same SHA-256 in the overlay (staged bytes included), every listed folder the same names;
2. every other path that was edited, created or deleted since is **not reachable**: its folder was not listed, and at least one segment of its path occurs neither in the text of any read file nor in the arguments nor below a listed folder. To read, clone or probe a path a program needs all its segments, from a text it read or from a listing;
3. a path behind a link into the live checkout is judged by the segments up to the link only (what happens behind it is not observed);
4. the same platform, architecture, Bun version, lock digest, patch files and judging sources (`🚉️land`, `🔬️test-file`, `🧪️testing`).

Anything unknown means: run it. No evidence is no reuse.

**What this does not see:** a segment computed from pieces shorter than itself; a direct `clonefile(2)` of a whole parent folder. The existing shadow run (`🪞️shadow`) repeats kept checks on workers after the landing and switches keeping off at the first difference; it stays.

## Where

- `🚉️land/👁️reads`: arm, collect, reachability, verdict store (`.cache/land-verdicts`, bounded), schema, fixture, Python oracle.
- `🔁️recheck`: with evidence the evidence decides, without it the rule of today.
- Store lookup before a test file runs: next round, next landing, after a refusal or a restart.
- Observation only for files that ran at least `observeFromSeconds` (nine files make up nearly all of the time).
- Later stage: the same on the workers, evidence returned with the row.

Not covered: the typecheck (its program is nearly the whole library, changed in every half hour) and the suite laws (they walk the checkout).

# 🌗️ Conditions of the main session (05:15, binding)

1. **Shadow first.** `reads.mode` is `"off" | "shadow" | "on"`, default `"shadow"`. In shadow the store predicts "keep", the test file runs all the same, and each prediction is recorded with its result. A wrong prediction is: predicted keep, and the run then has a failure that is not a live red. Nothing is skipped in shadow. `"on"` is a later, separate change of the policy, made only after several landings with zero wrong predictions; the count of predictions is reported beside the count of wrong ones, since zero of zero proves nothing.
2. **What cannot be observed completely is not kept.** Besides the reads in the overlay a verdict depends on:
   - the environment the test child gets: names and values are part of the key. Names that differ in every run (process ids, run ids, scratch folders, ports) are listed in the policy with a reason; every other difference refuses;
   - tool versions: Bun, Python environment, Rust toolchain, Node, managed tools of the route, by version or digest; platform, architecture, OS version;
   - the machine class (cores, memory class). Evidence of one class is not used on another;
   - processes it starts: their reads inside the overlay leave the same traces, their reads outside do not. A test file whose closure starts programs is kept only if every program is in a declared list with a known digest and reads nothing else that can change. The unit cache, the CAS, the fleet, the scheduler, the change journal, a running service, the network: never kept.
3. A file that is refused for good by rule 2 is named once with the reason, so that the gain is known before anybody counts on it.
