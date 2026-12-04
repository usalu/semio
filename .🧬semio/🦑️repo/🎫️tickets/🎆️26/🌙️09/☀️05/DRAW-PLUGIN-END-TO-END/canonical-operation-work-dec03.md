# Canonical Operation Work Accounting

The original operation-identity cursor lends one effect with a 64-unit ceiling to each prepared-operation turn. Canonical and hex JSON previously performed cursor operations without recording work on that effect. Each admitted JSON codec birth, identity installation, wrapper copy, pending hex output, or child encoding invocation now records one unit before mutation or source invocation. The work ceiling is checked first; insufficient work leaves the cursor unchanged. Grant, terminal, and depth refusals do not record a unit. An admitted child invocation that fails retains its performed unit and the child's existing partial receipt.

Pack, text, and encoded operation paths remain unchanged. The source enum is Copy, the child encoder admits at most one bounded step, and the modified source is 33,225 bytes, below 256 KiB. No build or test was launched for this change; the parent owns the queued native deferred-redo regression and strict publisher checks.

The existing Serde comparison now checks the actual effect receipt for both JSON modes: one unit for codec birth and each admitted turn, zero for insufficient retained grant, exhausted Work authority, a depth refusal, and terminal replay. It retains the language-neutral inputs and compares the complete wire bytes against Serde. The extended test has not yet been run.

## Managed wire test

Session 26986 was submitted through the shared prototype Cargo store for package `semio-os-store-operation-wire`, integration target `operation_wire` and the existing Serde-based JSON test filter. Transcript `🗑️generated/canonical-operation-work-serde-dec03.log`. This is the direct wire receipt check alongside the Draw adoption regression. The command has no test verdict yet.

## Admitted wire test inputs

Session 26986 received a 2,450 MiB physical grant and captured 177,588 files in snapshot `sha256:c705d5e4193f232ad785cd55c24d08c179d31035946685cfd3cab9f23057a368`. The active child’s working directory and matching snapshot receipt identified the checked root. Production code, the Serde comparison test and its neutral JSON fixture each matched the corresponding live file byte-for-byte. Their SHA-256 prefixes are `438e9208af9e38ee`, `4ba31a9aff45904c` and `fda8c7f25cd82ac4`. The captured test asserts admitted Work and zero Work on refusals and terminal replay, then compares both wire modes against Serde. Runtime proof is pending.

## Compiler image admission

The managed wire test holds its RAM grant while waiting on compiler image admission. It requested 18.5 GiB of writes. At one sample the image had 28.9 GiB free, the existing redo writer retained 14.1 GiB of expected writes, and the floor protected 3.7 GiB. That leaves approximately 11.1 GiB for the wire request. The compiler owner attempted to reclaim 7.7 GiB from idle lanes, incremental sessions and cold units. At the 125-second checkpoint, 13.2 GiB remained expected from the redo writer and the wire request remained live.

The repository unit-cache headroom owner chooses the most specific adequately sampled request class, using matching-lane temperature and a bounded 90th-percentile estimate. Its profile includes subcommand, target and when available the selected crate set. The running writer’s estimate decays over its learned ramp. An explicit fresh lane would make the retry cold. The interface review found no supported estimate override that preserves this exact test’s identity. Existing owner reclamation and reservation expiry remain the safe path. No new collector or job was started.

## Disk wait and pressure recovery

The managed wire request resumed after a 59.500-second host guard suspension of its capacity owner (PID 14155). The same session remained live and continued printing compiler image headroom diagnostics. At 598 seconds of disk wait, the reservation shortfall was approximately 2.7 GiB (27.8 GiB free, 8.3 GiB still expected from the redo writer, 3.7 GiB protected, 18.5 GiB requested). The redo run had reached 239 compiler announcements and started compiling the updated operation-wire library as a dependency. The focused Serde runtime verdict is still pending.

## Compiler image admission cleared

The same managed Cargo child, PID 11281 and request `f15803766903ff23`, recorded `inputs begin` at 1,107.149 seconds. This phase follows compiler image admission. A simultaneous process read found the child runnable at 93.4% CPU and with 2m 42.18s of accumulated CPU. The preceding headroom diagnostic at 1,040 seconds placed the request within approximately 0.2 GiB of its reservation. The wire test advanced without a restart or new GC request. Deferred redo reached 386 compiler announcements.

## Managed compiler execution

The managed Cargo ledger for PID 11281 and request `f15803766903ff23` records 605.818 seconds in input preparation, 15.339 seconds in graph planning and 5.564 seconds in source admission. It recorded the Cargo child start at 1,757.224 seconds, and the transcript reached 168 compile announcements. The wire assertion verdict remains pending. In this run the measured time in compiler inputs was much greater than graph planning and source validation together.

## Serde wire test verdict

The managed Cargo child finished the prototype test target in 7m 31s on captured snapshot `c705d5e4193f`. `prepared_operation_wire_borrowed_json_matches_serde_without_birth_or_owner_copy` passed. The native census is one passed, zero failed, nine filtered out, in 0.32 seconds. The test verified byte-for-byte Serde agreement for canonical and hex JSON, one unit of Work on admitted turns, and zero on grant, Work ceiling, depth and terminal refusal. The managed command settled with exit 0. Its final report found 164 live paths changed in the captured workspace inventory, with Cargo.lock first. The verdict applies to the managed snapshot.
