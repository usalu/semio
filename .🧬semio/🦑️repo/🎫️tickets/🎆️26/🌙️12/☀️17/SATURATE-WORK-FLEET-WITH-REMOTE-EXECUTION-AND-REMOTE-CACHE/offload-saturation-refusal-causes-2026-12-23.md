# Fleet baseline: causes of refused test files (2026-12-23)

Scheduler refusals since 09:40 (coordinator's count): memory 133, replica-behind 68, not-ready 38, queue-order 25.

## Memory for test files

Replay: `offload-saturation-testfile-replay.py` on 193 samples from each of g1-m10, 11, 14, 16, 18 (03:33 to 04:37). The floor is unchanged in every variant. Figures are the share of samples passing both gates.

| variant | light lane kept | light lane lent |
|---|---|---|
| (a) class booking 1536 MB | 9.7 % | 28.5 % |
| (b) learned peak of the file x 1.15, mean over 55 measured files | 15.0 % | 44.2 % |
| (c) 1536 MB, pressure charge only while pressure is measured | 34.6 % | 58.3 % |
| (b)+(c), per file | | 69.8 % |
| lower class default 1340 / 1140 / 940 MB | 10.9 / 12.7 / 16.3 % | 35.5 / 41.2 / 47.0 % |

* Real peaks of the 55 measured files: median 816 MB, p75 991, p90 1166, max 1659. The assumed median of 491 MB does not hold.
* (b) is already in force: the requester books learned x 1.15 (at least 512 MB) for a file it has measured. Only unmeasured files book the class value, and lowering that buys 1 to 7 points while p90 of real peaks x 1.15 is about 1340 MB.
* (d) is already in force: the idle light lane is lent to the lent class.
* (c) is the one large gain (+25 to +30 points). It loosens the guard for swapped and compressed memory, so it is an operator decision. Nothing staged.

## replica-behind

Measurement: `offload-saturation-replica-lag.py`, 240 s, each worker attestation against the hub's cuts.

* No worker was a segment behind. They miss bytes (mostly a few KB) of the currently busy origins (g1-m11, m14, m17, m18, server).
* g1-m10 and g1-m14 attested once in 240 s; at that moment they lacked content the hub already had at least 213 s (m10) and 113 s (m14) earlier. Workers with more attestations: m11 median 11 s, max 31 s; m18 median 28 s, max 151 s; m20 median 114 s, max 231 s.
* A worker waits 8 s (`wait.replicaMilliseconds`), then refuses.
* The requester asks for its newest applied cut over all origins. With 21 machines writing, that cut moves all the time.

Proposed (not staged): background measurement (the fleet baseline) fixes its cut once when it builds its file list and sends that cut for every file of the pass. The file digest check stays exact, so an edited test file is still refused (`input-differs`). The verdict then describes a tree at least as new as the pass start, which is what the red ledger records. Landing gates keep the newest cut. Whether this is enough depends on passes starting more than the lag (up to about 4 minutes) after the edits; a longer replica wait would cost worker slots instead.

## Missing bazel

* `repo fleet run tools verify --on=g1-m15 -- bazel`: pin 8.4.2, status missing.
* g1-m16: `worker-checkout-unavailable`; g1-m02: `queue-timeout`. Their lack of bazel rests on the test output recorded earlier.
* Fix: `repo fleet run tools setup --on=<worker> -- bazel`. It downloads `bazel-8.4.2-darwin-arm64` (58,602,460 bytes, sha256 pinned) from https://releases.bazel.build/8.4.2/release/. Not run: a download needs the user's own yes.

## A worker without a tool must not produce a red

Stage `~/.local/share/semio/missing-tool-stage` (not landed), blocker g1-server-1344.

* `🚉️land/🔬️gates`: a failing run whose output carries the toolchain's `missingTool` message (en or de) is `notVerified`, never a failure.
* `🚉️land/🛰️remote`: the fleet port answers `unavailable` for it, so the gate runs the file on another host instead of passing it unverified. This also refuses the rest of that gate's fleet run, as unmet needs already do.
* A local run on a host without the tool still blocks the gate, without naming a red.
* New test `🚉️land/🔬️gates/🧪️tests`: 6 pass, run from a scratch copy with imports pointed at the live tree (not through `repo stage test`). Existing `🧪️tests/🔮️predicted-wait` passes on the live tree only.

## Decided: the pressure charge stays as it is

Decided by the coordinator on 2026-12-23 after the replay below. Do not retry a charge that applies only under measured pressure without new data.

### Pressure charge only under measured pressure (the replay)

Replay: `offload-saturation-pressure-charge-replay.py`. Rule: no charge while the OS level is normal and the swap counter has not risen for the window. Counts are sample x measured file pairs. "Below floor" means: the lowest available memory of the next 3 minutes, minus not-yet-used grants, minus the file's observed peak, is under 3276 MB.

| window | lane | admitted today -> new | added | added below floor | worst margin |
|---|---|---|---|---|---|
| 60 s | kept | 15.0 -> 32.4 % | 9203 | 1076 | -2731 MB |
| 60 s | lent | 44.2 -> 56.1 % | 6335 | 845 | -2937 MB |
| 180 s | kept | 15.0 -> 23.8 % | 4620 | 465 | -2589 MB |
| 180 s | lent | 44.2 -> 49.2 % | 2649 | 507 | -2937 MB |
| 300 s | kept | 15.0 -> 20.0 % | 2654 | 295 | -2589 MB |
| 300 s | lent | 44.2 -> 46.5 % | 1233 | 207 | -2713 MB |

* The condition "no added admission pushes the machine below the floor" fails in every variant. Not staged.
* Today's rule also has such cases: 20 of 7987 (lane kept), 1433 of 23440 (lane lent). The margin counts every drop in the following 3 minutes, whoever caused it, so it is pessimistic.
* The charge is not mainly old swap. The compressor credit it takes back (50 % of about 3000 MB compressed) already reaches the 1228 MB cap: dropping only the swap part adds no admission at all.
* This replaces the figures of variant (c) above (58.3 / 34.6 %), which ignored swap activity.
* Samples are 20 s apart, the swap counter in the live code is cumulative, so the real rule would admit at most what is shown.

## Pass cut for the baseline

Stage `~/.local/share/semio/pass-cut-stage`, lands after `missing-tool-stage` (both edit `🚉️land/🛰️remote`). The baseline's fleet call takes one cut at its start and sends it for every file; gates are unchanged. The call comes after the verdict keys are computed, so a stored verdict is from a tree at least as new as its key. New test `🚉️land/🧪️tests/📌️pass-cut`: 1 pass, from a scratch mirror; `repo stage test` and `land check` not run. The first files of a pass can still be refused while workers catch up.

* Excluding m02, m15, m16 from bazel tests: the port can only pin one worker, not exclude. Not done.
* With `missing-tool-stage`, one host without a tool makes the whole fleet call answer `unavailable`, so the baseline then measures all files of that call on the hub.

## Combined stage (replaces missing-tool-stage and pass-cut-stage above)

`~/.local/share/semio/missing-tool-stage`, rebuilt. A worker without a pinned tool is now a typed lack in the client (`🔌️client`): every other Ready worker is asked, also beyond one round of four candidates. Only when none is left is the file unavailable; the baseline then records it as unverified and does not run it on the hub, while a landing gate runs on the hub. A lack does not teach the file's memory peak. `pass-cut-stage` is merged in and removed. 67 pass, 2 skip, 0 fail for the changed test files, from a scratch mirror with the repo's bun; `repo stage test` and `land check` not run.

## Largest memory saving without a replica engine change (read only)

`offload-saturation-memory-tree.py`, 965 samples. The daemon tree is 4085 MB median, of which `repo replica run` is 2902, leaving about 1180 MB for all standing roles (health 213, agent 193, pool 122, ready 281 MB as separate bun processes, warden 130, each only when among the listed processes). The largest block outside it is the MCP servers of local agent sessions (`semio-os-mcp` and its TypeScript hosts): median 977 MB summed, listed in 68 % of samples, up to 6 processes on g1-m16, 4.5 to 7.8 hours old, about 200 CPU seconds each. Closing them when idle (and starting on the next call) is the largest candidate. Idle test-type subjects (under 1 CPU second in 5 minutes) are small and uneven: median 0, 0, 543, 353, 18 MB on m10, 11, 14, 16, 18. Merging the sidecar processes would save only their repeated runtime overhead, which is not measured. Replay with freed memory (admitted share, lane kept / lent): 0 MB 15.0 / 44.2 %, 500 MB 28.1 / 56.1 %, 1000 MB 43.6 / 67.1 %. These are upper bounds: footprints include compressed pages, so `available` rises by less than the footprint freed.
