# Go launcher execution peak qualification

[go-execution-peak.ts](./go-execution-peak.ts) is a prepared qualification input. No cold or paired compilation started during the held Rust release. The current light identity check hashed 85 files and 28 canonical overlay entries, returning `3d8767a0c8b821f1f4407cfbbc406359c68bce19065c1db62cd13110aa60474e` in run `20261216T072923670Z-17860-hzz1an`. Its deliberately unfunded trial refused before the toolchain or artifact store opened, in `20261216T072923670Z-17859-pwl40k`.

## Running once release capacity is available

Run from the intended Repo checkout with the script's absolute ticket path. Use the reviewed freshly computed digest for that checkout.

```sh
repo tools exec --light bun -- '<ticket>/go-execution-peak.ts' --identify
repo capacity run --memory=3584 --language=en -- repo tools exec --light bun -- '<ticket>/go-execution-peak.ts' --pair '<reviewed sha256>'
```

Use `--cold` if a single pass is appropriate. The paired mode runs the exact same test command twice and disables Go test result caching with `-count=1`. Its flags cap Go build workers and test parallelism at one, and `GOMAXPROCS` at one. The issued timeout is six minutes for the complete sequence. The proof requires the installed Go distribution. Module proxy, sum database and tool auto-fetch are disabled by the supplied environment where enforced by the canonical toolchain. The launcher module currently declares only its own module and Go version. The baseline canonical driver had 127 passing test/subtest rows and occupied about 54 seconds with one Go compiler worker. Cold storage work is expected to add compiler/linker activity and therefore uses a conservative 3,584 MB retained one-job grant through the same gate as other managed runs. This booking is a starting qualification budget. The prior 2,925 MB public quote is an observation about admission, and neither quote establishes actual Go peak memory.

The probe rereads the live grant through Repo's physical grant API, requires retained capacity, one job, one CPU, and a process-tree relationship to the holder. It samples that root through Repo's host observer so each reading includes the grant holder, nested tool launchers, the Bun probe and its live Go descendants. macOS uses the platform footprint path, Linux uses proportional/private accounting from process data, and Windows uses the framework's native process table. Repo can fall back to resident memory for inaccessible process readings. Review the observer warnings and max sample gap with the result. The target sampling interval is 200 ms. Each receipt reports the sampled peak, intervals and missed observations for that pass. Polling can miss brief peaks. Sampling covers the canonical Go overlay and command path and the live holder overhead during it. Earlier startup and dependency/graph preparation are outside its timed window. Keep that overhead independently reserved on the public route.

## Custody and identity

The canonical tool overwrites ambient `GOCACHE` and refuses a cache path outside the diagnostics callback. Both modes use a uniquely scoped, issued diagnostics run. The empty cache is checked before the cold pass. Paired mode reuses that same issued cache within one shared outer callback and checks that the cold pass populated it. The canonical owner retires its own bulky subdirectories when the callback settles. Existing central run-log and diagnostics retention remain with their current owners. The ticket input writes no standalone output file and prints only its digest or aggregate measurement to stdout. No arbitrary ticket path is passed in place of leased compiler scratch. If a stricter experiment requires even the physical Go cache files under a ticket path, it would need an existing supported ticket-backed diagnostics store. Overriding Go's environment cannot supply that custody.

The approved digest binds the named local source files, the canonical virtual-to-physical overlay, source/contract fixtures, runner/gate inputs and Go workspace manifests. The script rehashes them before execution, between passes, and before publication. This is an exact current-source observation at those boundaries. A mutable live checkout can still change and revert between observations. For immutable execution, launch from a usable held source checkout and repeat the identity step there. The digest does not attest the complete transitive TypeScript module graph or source read by an earlier public graph-building phase.

The probe does not clear unrelated output, allocate a second Rust build, or change any resource policy. No actual cold/warm memory result has been obtained.

## One-worker macOS result

Run `20261216T123725979Z-86153-2z98e8` exited 0 with one job and a 3,584 MB grant. Cold ran for 73.122 s and peaked at 407 MB across 314 samples. Warm ran for 4.435 s and peaked at 228 MB across 19 samples. No samples were missed. Largest gaps were 300 ms and 239 ms. Go test result caching was disabled. The public planning and dependency phases require separate resource measurements.

## Compact one-worker grant

Run `20261216T130222161Z-31408-b4m3s3` ran the same capped launcher suite after the cancellable planner change, using a fresh source digest `3e49c520559be617a9d226aadd5e0dfc51cfe9aa4e91efe1866b5b0457e8f96e`. The Repo gate granted 1,024 MB and one job. Cold completed in 73.136 s at 466 MB peak across 312 samples, and warm in 4.463 s at 232 MB peak across 19 samples. There were no missed samples or warnings. The largest gaps were 334 ms and 249 ms. The first compact attempt was correctly refused after its source digest changed before admission. This qualifies the isolated compiler-stage experiment on this host. The ordinary scheduler reservation policy remains under its existing owner.
