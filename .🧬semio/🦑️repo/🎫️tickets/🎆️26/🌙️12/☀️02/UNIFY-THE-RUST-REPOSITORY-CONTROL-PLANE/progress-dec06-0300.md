# Control plane progress on 6 December, 02:59 CET

## Delivered and measured

Three public graph reports now use the Rust store writer. The English and German checks for `show project`, `show projects`, and `show targets` passed 78 assertions covering output or refusals, durable report bytes and cancellation. The whole-graph report regression added 22 checks, bringing the public matrix to 100 passing assertions. The project comparison on the same retained fixture took 2.225 seconds in Rust against 31.540 seconds through the script. The other two native views took 312–498 ms in these samples. Cancelling a blocked write preserved the prior file. See [graph report qualification](native-pinned-show-report.md).

Rust now reads a tool alias pin once per resolution, and execution reuses a single validated policy. Live workspace registry removal, replacement and restoration are checked on every request. A real CLI passed six localized registry and four alias checks. The new shared Rust resolver also passes all seven framework tests. The final CLI rebuild completed in 1m55s. Both binaries produced identical output across 70 macOS inventory launches, and the extracted version passed all ten localized registry and alias checks. See [resolver qualification](framework-tool-resolution.md). The repeat-policy benchmark fell from about 3.02 ms to 0.018 ms for 64 lookups in a debug build, excluding disk I/O and process startup. See [registry ownership](rust-tool-registry-ownership.md).

The capacity ledger now prevents two nested workers from claiming credit for the same physical memory. Both independently rooted workers still receive credit. After adding the missing device filesystem to our test guest, the ownership test passed inside a real ARM64 Linux kernel as well as on macOS. The forked lock regression also passed on both. Windows evidence is cross-compilation and linking. Native Windows runtime verification remains open. See [memory ownership](nested-base-credit.md) and [lock release](native-lock-owner-release.md).

The dashboard retains less data while rendering the Fleet view. Maximum live allocation in the measured frame path fell from 984,821 to 524,288 bytes. Median first Fleet label improved in both locales, but worst-case results were mixed. A 24-launch small-fixture probe did not reproduce the earlier 610 ms tail. A retained-fixture rerun reached the first label and then macOS failed to reap its actor within 30 seconds. We bounded the probe wait and do not attribute that tail to a particular component. See [dashboard measurements](dashboard-retained-fleet-copy-cost.md) and [probe limitations](dashboard-startup-tail-attribution.md).

## Forecast and constraints

At 02:58 the sealed historical release had emitted 309 of 458 expected build events, with 255 recompiled artifacts, zero compiler errors, and its final link still ahead. Its owner estimated 18–25 minutes remaining, roughly 03:16–03:23 CET if throughput holds. This revises the earlier 02:58–03:09 window. The event count measures build progress, not percent of time elapsed. This release has a different source identity from the new public CLI. The next independently verifiable milestones are its linked artifact and qualification of the next script-backed command.

The full all-Rust gate has no defensible completion date yet. Remaining work includes script-backed graph and tool execution paths, release qualification for current sources, native Windows coverage, and the loaded dashboard latency tail. The [tool route inventory](script-tool-routes-after-resolver.md) identifies public Go verification as the next bounded tool migration.

## Resource use

All four agent slots have assignments covering coordination and integration, release, graph migration, and read-only audit. The latest host sample had ten logical CPUs at 0% idle, 15 GiB of 16 GiB RAM in use and 761 MiB unused. The release owner measured 4.91 GB free storage. CPU, memory and disk are shared among the concurrent jobs. Admission briefly queued the final 1,536 MB resolver build and then started it. No extra compiler was launched to fill the remaining RAM.

## How future agents can finish faster

1. Build once for each source, lockfile, toolchain, target and profile. Share immutable binaries and record the digest with each result. This makes it possible to reuse a build across language, cancellation, and performance checks without silently testing a different concurrent edit.
2. Put execution policy and tool discovery in one Rust framework module. Keep CLI, dashboard and agent frontends thin. Maintain language-neutral fixtures and compare real public output with an independent oracle. Run focused crate tests before linking the whole CLI.
3. Have admission report queue delay, requested memory, free backing storage and current owner. Reclaim idle compiler caches under their profile locks and allow independent low-cost work to continue while links wait.
4. Track each public operation, the implementation that actually executes it, its external workers, cancellation evidence, and native target coverage. Use that list to assign disjoint migrations and estimate remaining work.
5. Benchmark phases independently on retained realistic fixtures. Record first paint, time to Fleet data, input latency and shutdown separately, with balanced locale order. Bound teardown and distinguish incomplete samples from valid latency results.
