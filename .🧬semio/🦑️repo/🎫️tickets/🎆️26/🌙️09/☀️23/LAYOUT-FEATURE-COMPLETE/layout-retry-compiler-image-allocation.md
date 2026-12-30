# Compiler image space for the Layout retry

The compiler image mounted at `/Users/ueli/.l/3f08/x/p-16c1dec9/m` reported 6,947,704,832 available bytes at 06:19:35 UTC (repo run `20261227T061935120Z-43753-uoeh1h`). The most recent Layout attempt required 6,953,762,268 bytes. The parent of the mount is a different filesystem and reports host capacity.

The nearest proven reclaimable work is the prototype capture `cargo/prototype/captures/cargo-artifacts-4GZ9Hd`, currently live. It contains 132,517,888 allocated bytes in singly linked files. An open-handle check (`20261227T061806795Z-33769-thio9d`) found PID 56494 reading one of its capture shards. Subsequent process inspection identified the owner as `components describe stdio stdio-cad --profile prototype --facet model --snapshot-sources`, using prototype lane `qf63d9d`. The lane is attributed to agent `01a2b482-2522-7af2-b8f9-40dc9507d58a`.

The Cargo artifact capture owner creates this exact private path with `mkdtempSync` and removes it in its `finally` block at `native-build/🟦️.ts:1645`. Let the owning command finish, or have the owner request orderly cancellation through its invocation control, and recheck free bytes on the mount before the Layout retry. The captured allocation should cover the observed admission shortfall. No filesystem cleanup was performed.

The settled Layout run folders searched contain only owner records and retained reports. The other available caches inspected contain build units, completed stage entries, the published guest, or provenance receipts. No separate allocation was identified as eligible for immediate owner-approved collection.

The first amended retry exited at compiler-image admission before compiling browser units. It required 6,953,762,268 free bytes and found 6,946,689,024. The compiler image returned to 7,091,687,424 free bytes without manual cleanup at 06:22 UTC. Run `20261227T062230158Z-53829-17gzhs` admitted the same derivative source and resumed the build.
