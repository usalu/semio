# Remote-Cache Status Completion and Signed Transport

## Public Mac ARM64 Timing

The full command used isolated loopback HTTP with all three registered backend probes. End-to-end and phase values are medians of three executions. The retained presenter is the same command implementation called with its existing tool registry and authorization policy through the pinned script runtime.

| Observation | Previous native | Updated native | Retained presenter on updated source |
| --- | ---: | ---: | ---: |
| No endpoint or enrollment, full process | 210.58 ms | 33.36 ms | 72.85 ms |
| Configured loopback, full process | 508.72 ms | 357.42 ms | 219.71 ms |
| Configured loopback, first server request | 77.32 ms | 60.98 ms | 63.31 ms |
| Configured loopback, first request through last reply | 254.89 ms | 197.85 ms | 153.19 ms |
| Configured loopback, last reply through process exit | 168.90 ms | 88.99 ms | 3.31 ms |

The updated native profile attributes 229.264 ms to the owned observation wait and 85.795 ms to report validation and assembly in the profiled loopback sample. Rust now validates an already-decoded JSON value using exactly the transitive definitions referenced from the public Status schema. It produces the unconfigured result directly only when the exact policy contains no default endpoint, the endpoint environment is empty, and both routed machine enrollment and cached-facts files are physically absent. Existing, inaccessible or changed authority still goes through normal refresh.

The installed released entry and the previous native entry both exceeded the 40-second per-process cutoff on the enrolled checkout before the transport exit fix. The released entry also exceeded that cutoff on the private fixture. The retained direct presenter above provides the controlled script comparison. The enrolled native observer subsequently finished the public command at its default timeout in 5.463 seconds, with a stale facts state, accepted backend probes, and a valid server document. This sample used the earlier Rust executable with the corrected live transport. The final executable was `f12ca2fd8f79c10b250610c4dba05a892e757b3fbea812e7b04ebdc833c4fd3b`. [Before fixture timing](🗑️generated/remote-cache-native/completion-fixture-before.json) · [After fixture timing](🗑️generated/remote-cache-native/completion-fixture-after.json) · [Initial enrolled attempts](🗑️generated/remote-cache-native/completion-before.json) · [Completed enrolled sample](🗑️generated/remote-cache-native/enrolled-default-after.json)

## Exit Lifetime and Authorization

Sampling an owned observer that remained resident after an external measurement cutoff showed asynchronous threads blocked in `openat` while the main runtime waited in `kevent`. The private one-observation process now exits after its closed frame has flushed, so losing mounted-store I/O from a bounded operation cannot keep a deliverable result waiting for runtime exit. The measured cutoff originally killed the frontend only. The detached observer processes from that run were identified and stopped. The maintained timing harness now uses terminal cancellation and checks the bounded cleanup.

The shared authorizer clears request deadline timers and forwards cancellation to the authorization probe. Once authorization resolves, the three independent, credentialed backend probes overlap while preserving catalogue order. The server report is requested after the probes settle so its counters retain their existing observation boundary. An identity registration read error no longer triggers a speculative write. A genuine missing registration can still publish, and an existing different registration can still update. The public fixture holds all backend probes at a three-request barrier, exercises physically stalled facts and registration files, verifies the stalled registration is preserved, then removes the fixture registration and observes the normal publication. It also checks cancellation after a real progress line, bounded oversized reports, all response failure classes, language fallback, and redaction.

The macOS fixture suite passed in 26.638 seconds. The credentialed TS observation remains the sole owner of Ed25519 signing, X25519/AES sealed exchange, TLS trust, and credential origin rules. The existing native HTTP client ports are either bootstrap downloads without signing or limited repository HTTP clients. Neither owns the equivalent fleet credential and sealed exchange path. Every configured observation uses the credentialed transport policy. [Public process verifier](verify-public-remote-cache-status.py) · [Run receipt](🗑️generated/remote-cache-native/completion-public.log)

The final executable’s enrolled default sample finished in **5.185 seconds** with a valid server document, successful authorization for all three probes, and facts identified as stale. The native profile records 4.607 seconds in observation and 471.958 ms validating and assembling the larger real report. The live sample identifies its credential source as the environment. The separate Linux fixture verifies fleet-identity credentials and sealed exchange through the exact native entry. [Final live profile and receipt](🗑️generated/remote-cache-native/enrolled-completion-final.json)

## Linux Kernel Execution

The gated Cargo cross-build produced a native AArch64 Linux musl executable with SHA-256 `3bde1b9430171e9f483f5c7ed39226fb1fee27fce55fb5bc7e4c1c6fa524f376`. The admitted 1 GiB guest ran Linux 6.18.60-0-virt on AArch64. Its first public invocation proved the no-enrollment Rust fast path. The fixture then enrolled a private member and server, published the sealed-cache facts, confirmed an unsigned GET was refused, and verified the ordinary public command produced authorized observations for all three backends, complete server status with the sealed transport, and German text plus JSON. The final Linux run also confirmed a sealed POST reached a deliberately held loopback endpoint. Sending SIGINT to the real public process yielded exit 130 and no success output in 88 ms. The guest ran the actual physical observer and registered adapters with the pinned Linux ARM64 Bun artifact and hash-checked system libraries. The host allocation and disconnected guest were released after the pass. [Gated cross-build](🗑️generated/native-remote-cache-completion-linux.log) · [Kernel verification](🗑️generated/remote-cache-native/linux-kernel-final.log) · [Guest verifier](verify-remote-cache-linux.py)

## Windows Boundary

The current Windows x86_64 source-envelope audit, including actual generated sources, passed with 187 files, 3,128,791 bytes, and 17,911 active lines. The origin-scoped desktop fleet status call failed without readiness data. There was no verified Windows execution request for this proof. [Source envelope](🗑️generated/remote-cache-native/source-envelope-win-completion.json)

The normally admitted pinned Cargo check for `x86_64-pc-windows-gnullvm` compiled the new Rust status leaf and its neutral test sources in 31.89 seconds. This is cross-compilation evidence. A native Windows kernel run remains unverified. [Windows cross-check](🗑️generated/native-remote-cache-completion-win-check.log)

## Direct Cargo Package Entry

The package now declares the root workspace explicitly. The pinned Cargo `locate-project --workspace --manifest-path` check resolves the same checkout Cargo manifest as root-owned builds. [Workspace ownership receipt](🗑️generated/remote-cache-native/manifest-locate.json)
