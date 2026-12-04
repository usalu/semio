# Source Cost in Graph Queries and Planning

The native command’s compiler inventory reads lengths from the original authorizer capture. It no longer clones all source buffers to build metadata for the Rust spool. The public byte-returning API still copies mutable buffers, and the same materializer reopens and hashes the admitted sources. Stdout-only current graph queries take the Original command lease and Graph custody without opening Diagnostics. Queries with `--file` still acquire the Diagnostics store and use the existing report writer.

The graph inference observation authority now uses the existing bounded settled-read cache for semantic parsing of physical source. Sync, async, and paired parsers reuse exact source bytes when the physical stamp still holds. Each parser receives its own buffer when it needs to run. The ordinary semantic observation still records the parser result and nested facts. The existing racy-file rules, size caps and separate pinned filesystem views apply. Rewrites invalidate the settled entry and edge evidence as before.

## Installed Native Public Route

A baseline warm `repo graph --graph-policy=current --json` returned the typed no-seal result in 4.19 seconds. The 34,622,298-byte Rust spool took 362 ms, source memo validation took 151 ms, and the child opened and reserved the Diagnostics store before it opened Graph.

Three subsequent ordinary probes completed with the same typed result and empty stdout. The cold source check took 1,677 ms, while later memo checks took 74 and 78 ms. Rust spooling took 265–295 ms for about 34.6 MB, and the child opened only the Graph store. These probes took 12.34–14.28 seconds overall while an active planner was scanning the checkout. The profile did not attribute the extra elapsed time to the Rust spool. With explicit fleet and progress spans added, a fresh source run took 4.90 seconds, including 265 ms native spooling, 190 ms checking fleet metadata and 42 ms sampling current progress. It still returned the typed no-seal result with zero stdout. The `--file` variant preserved `diagnostics.opened`, then reached the same typed refusal because the requested graph lacked a seal. Successful file byte parity was established by the earlier [native projection proof](native-graph-projection.md).

The selected planner’s large grants are a separate operation. An actual report from PID 13128 recorded 183,593 observations, 216 of 626 finished owner checks, 49,280 verified memo rows, 2,161 MiB of managed memory and 1,089 MiB of sampled physical footprint. Useful retained-byte counters are roughly 8 MiB of parser images and 17 MiB of settled file reads at that point. Heap type census showed millions of strings, objects and arrays. Estimated collection sizes alone overstate the actual byte sizes of those two capped caches. A later report reached 624 of 624 owners, with 1,371.5 MiB managed and 2,233 MiB physical. No live planner was restarted or signaled, so these numbers are observations of existing work, not an end-to-end before-and-after memory measurement.

## Repeated Parser Inputs

The neutral benchmark used 625 owners, 2,500 observations of 16 shared 128 KiB source files, exact authored source bytes, and the same parser and observation authority on both paths. The direct path uses the controlled filesystem port to force the former repeated read behavior and counts its reads explicitly. The settled path uses the live filesystem and retains the 16 verified inputs. Three repeats of the comparison produced the same 16 semantic facts and the same independently generated parser output SHA-256 `5e90f4bffa22b486e63c810d0c5ac5b2d4e1938facbe171fc758bcc99d218561`.

| Source access | Time |
| --- | ---: |
| Direct, 2,500 counted source reads | 181–237 ms |
| Bounded settled reads | 14–52 ms |

The benchmark isolates repeated reads and hashing. It does not quantify the total working set of the live planner. The proof script is `measure-settled-semantic-sources.ts`.

Nine semantic observation tests passed with 84 assertions. The exact read count test ensures two independent parsers can share one physical read, protects both from a mutating parser, preserves semantic-only observations, and checks that a rewrite forces a new read. The compiler and actual native materialization tests passed with 24 assertions, including independent esbuild imports, runtime-data membership, identical admitted inventory metadata, byte-for-byte Rust snapshot parity and stale-source refusal.
