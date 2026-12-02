# Cargo unit "removed" under a running build (2026-11-30)

Evidence: `🗑️generated/nested-par/din4108/q6.err` (the failing run), `vdi3805/q6.err` (no such error), the lane event log `.cache/b/r/m/u/x/p33b935.jsonl`, the offload log `x/offload.jsonl`, `fill.jsonl`.

## Finding in one line

No collector removed or relocated the unit. The unit was announced to Cargo before its Cargo-named outputs existed: an offloaded (peer compiled) unit wrote its outputs under the canonical `-C extra-filename`, forwarded the compiler's metadata announcement to Cargo, and linked the names Cargo looks for only seconds later. The dependant started in that window and failed with `extern location ... does not exist`.

## Timeline of lane `p33b935` (local time, from the event logs)

- 13:03:20 `case_kit` and 13:04:02 `meshing`: both miss the cache and are offloaded to peer `Mac.fritz.box-6823` (`remote-claim`, then `offload-run`).
- 13:05:34.5 `offload-run` of `case_kit` ends (`download and write 1398 ms`: the peer's outputs are written into the local `out` directory, under the canonical suffix); `meshing` ends 0.15 s later.
- 13:05:34.5 `async_macros` (a dependency of `semio-s-plugin-norm-structural-scene`) finishes.
- 13:05:35.0 the wrapper of `semio-s-plugin-norm-structural-scene` (pid 21663) starts, cannot read the extern `case_kit` (`bypass ... unreadable-input: extern semio_s_plugin_norm_structural_scene_case_kit`, 1201 ms), rustc fails with the same message for `meshing` and `case_kit` (the logged `.rmeta` names carry Cargo's suffix `a415cd4f1a3a30db` and `c7a735c2d2d914b0`), the unresolved imports follow.
- 13:05:39.0 the `miss` events of `case_kit` and `meshing` and, at 39.1, their `publish`; only after that the wrapper links the Cargo names (`linkCargoNamesV1`, last step of the unit).

So the wrapper held back the unit for about 4.5 s after the peer's result arrived (completeness check, digesting, publish), and Cargo had been told the unit was done at 13:05:34.5.

## Why the collectors are not the cause

- Timing: the only reclaim of the image ("freeing 3.3 GiB ...") ran while the command still waited for headroom, 905 s before it compiled anything; `fill.jsonl` shows the lane growing from 287 MiB to 2565 MiB without a drop until the failure (13:05:26); the first drop (to 2399 MiB, 13:06:04) comes after the build failed and released the lane.
- Holder protection: `buildHolderLiveV1` (lane marker, build lease, Cargo's build-directory lock, unit lock), the profile lease and compiler locks taken exclusively before any removal (`collectUnitsV1`), the lane marker plus claim (`removeLaneV1`, `pruneLaneUnitsV1`) and the compiler-held guards of the temporaries, incremental, runs and targets collectors all key on the lane `u/l/<id>` of the profile directory and were consistent for `p33b935` (profile `u/l/p33b935/prototype`, lane id matches `^[a-z0-9]{1,12}$`). Both `lane` and `profile` keys were checked; neither is wrong.
- The twin wait (new this morning) only chooses a lane; a twin starts its own lane id and never writes into another lane's directory. The units of `p33b935` were produced in `p33b935` only (every event of the file carries that lane).
- Superseded runs and units are judged only for idle profiles; a lane with a live marker is skipped before any judgement.

## Root cause

`📜️script.ts` forwarded `remote.stdout` / `remote.stderr` (which contain the artifact announcements: Cargo starts the dependants of a pipelined unit at the `.rmeta` announcement) at the end of the compile step, but linked the Cargo names (`linkCargoNamesV1`, needed because the unit is compiled with a canonical `extra-filename`) only as the last step of the unit, after completeness check, digests, dependency writing and the publish to the cache. The two other paths were already correct: a local compile links per announcement (`run`'s `artifact` callback), a cache hit links before forwarding its messages (`serve`). Only the offloaded path announced before linking, and the window grows with machine load (here 4.5 s).

## Fix

- `🧭️remap/🟦️.ts`: new `announceLinkedUnitV1(link, messages, write)`: links every output under Cargo's names, then hands the messages to `write`; a failing link never withholds the messages.
- `📜️script.ts`: the offloaded outcome is forwarded through `announceLinkedUnitV1(linking(), remote, ...)` instead of two direct writes; the final link after the publish stays (the dependency file is rewritten from its canonical form there).

## Tests

- New corpus `🧭️remap/🧪️tests/📣️announce/🔣️.json` (offloaded library, unit with equal names, unit without extra filename, sidecar files), TypeScript `🟦️.ts` (names present at the moment of the write, messages forwarded once even when linking fails, the launcher uses the function and never writes a peer's messages directly) and the independent Python model `🐍️.py`. Written first: it failed without the function.
- Results are listed in the final message of the session.
