# Control-plane delivery status, 6 December 2026

## What works

A real signed fleet checkout on g1-m06 reached execution in 2.647 seconds, streamed output and exited successfully with 13 passes and two skips. That run used source 714881562695. The current release candidate is a different source, 3295c7fcadc4. Its immutable inventory covers 175,374 files. All 38 selected inputs matched the producer's expected hashes. This establishes what is being built. Public acceptance of this candidate is pending.

## What changed

- Release capture now settles the lockfile of the Cargo workspace owning the selected manifest. Previously it encountered 191 lock roots for a CLI that needs one. The initial capture took 402 seconds. Subsequent captures took 73 and 114 seconds. Host load and observation count varied.
- The Rust CLI generates both languages’ root command tables at build time. Source-budget checks pass. The actual startup improvement awaits paired executable measurements.
- A real Linux compile found a missing direct dependency on the Print custody crate. The manifest and lockfile now agree. The ARM64 Linux compiler type-checked the entire CLI. Full linking and execution are separate milestones.
- Release publication now creates its state directory before allocating a temporary directory. Tests use linked native executable fixtures. The generated-source Cargo path now works from an authenticated sealed checkout. The live Cargo test for the styling crate passed.
- The cache owner now distinguishes lock contention from a slow scan. Its deployed dry run identified the guard-sweep lock holder without removing data. A signed fleet action subsequently succeeded after earlier storage failures.

## Timing and remaining work

The next deliverable is a linked macOS candidate with English and German CLI and MCP checks and paired startup measurements. Linux qualification includes running the binary in a guest. Windows cross-compilation and native Windows execution have separate evidence requirements. At launch both cross builds were waiting for admission. The prior Linux attempt reached a compiler error in about 13 minutes after starting. That is a reference for compiler feedback, not a release ETA. The Windows peer was still staging its workspace after more than three hours. There is no verified end time for Windows or the complete Rust migration. Remaining scripted routes and the test-file provider handoff still need native acceptance.

## Resource use

All four chat slots are assigned, with one coordinator and three Sol implementation agents. Terra agents completed earlier read-only investigations. Four local reservations were running when the two cross-platform requests queued. The 16 GiB host reported about 1.5 GiB spare under its managed budget, below either 3.5 GiB request. Productive parallel work includes the remote signed execution, Rust implementation, and independent fixture and source verification.

## Development speed

1. Reuse one content-addressed source inventory across builds and verifiers. Resolve the owning workspace before touching lockfiles. Preserve hashes for the linked binary, input inventory and fixture versions so another agent can reuse the same result.
2. Put cheap target-specific checks ahead of expensive links. Assert direct dependency ownership against each frozen Cargo graph, type-check changed consumers, then run full compilation and native smoke tests. Keep native Windows, cross-Windows, Linux guest and macOS results distinct.
3. Derive CLI, TUI and agent routes from one typed command contract. Exercise the real public entry points with shared language-neutral fixtures and independent reference outputs. Track remaining scripted routes explicitly.
4. Schedule builds by measured memory and cache locality. Show admission reason, reservation owner, actual executing host and cancellation state through the same public gate. Share compiler results for identical inputs and avoid duplicate work.
5. Record paired startup and interaction latency for both languages in release acceptance. Measure time to first dashboard frame, first task event, and cancellation acknowledgment independently. Publish the observed timings alongside correctness results.

## Latest queue observation

The macOS release obtained host admission. The shared Rust image lease placed it behind a progressing build and an earlier exclusive garbage-collection request. The observed lease graph had no cycle. A live follow-up routes a language-only invocation directly to root help. The prior accepted executable produced identical output for both flag spellings and explicit help in English (44,447 bytes) and German (48,985 bytes). That change and the private test-file handoff were made after the release seal and need successor qualification.

The ARM64 Linux compiler subsequently type-checked the live test runner, Print owner, and full Rust CLI together, including both follow-up changes. Execution of that successor remains pending.
