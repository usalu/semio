# Admitted Native Execution Plan

## Existing public baseline

The Rust frontend's ordinary Semio run-many execution currently hands the admitted project selectors to a Rust subprocess, then sends a second graph projection to a separate Rust subprocess to plan the resolved task IDs. Affected uses an analogous Rust affected-project subprocess before its Rust task plan. A direct run resolves one literal target in TypeScript before sending its task plan. The dry-run task model already joins raw selection and dependency planning in Rust.

Two archived public run-many captures measured 26.2 ms + 5.9 ms and 24.7 ms + 5.5 ms in the two native planning stages, ahead of any task execution. Both used the same private fixture graph; the elapsed differences include child launch and verified tool resolution. The split receipt fixture completed native and retained real task execution previously.

## Native execution boundary

The worker receives the projection of the held graph whose exact bytes the current builder already authenticates. It returns the raw selected task IDs with the normalized dependency closure and task arguments policy in one bounded response. Store-receipt retry uses the raw selection to choose which repaired tasks receive caller arguments. The scheduler binds executable definitions to the held source graph. The existing owners continue to enforce task process admission, stores, watch, readiness, cancellation and nested orchestration provenance.

Acceptance compares real public runs from the same authorized private graph across direct, multi-target and affected operations including successful execution, literal forwarding, cancellation and empty affected output. The new selector is capability-gated by the same runtime-owned worker contract, never an ambient filesystem or graph authority.

## Current baseline replay

The public receipt comparison replay passed 135 assertions on macOS using the previous immutable frontend and the retained entry. Direct execution, run-many, affected with explicit files or Git inventory, empty affected, task failure and cancellation all settled with matching output and process observations. The repeated run-many worker time was 32.1 ms across two launches. Explicit affected was 21.8 ms and Git-affected was 22.6 ms across their two workers. Empty affected finished after only the old affected selection worker, at 6.2 ms. The previous binary refused the new request shape with exit 2, which establishes that the new native marker must come from the rebuilt executable.

## Owning package checks

The task-model and graph packages passed all 21 locked Rust tests. The neutral corpus covers raw versus configured identities, direct and transitive argument forwarding, an empty affected set, unmatched run-many, cycles, denied arguments, cancellation, and rejection of multiple or ambient selection sources. Strict Ajv verified the new request and existing dry-run request independently. The source and test TypeScript scope passed with no diagnostics. Physical Linux and MSVC audits passed for both Rust packages. The MSVC graph input shrank from 261,288 to 261,072 bytes against its 262,144-byte cap by sharing the dry-run request shape.

## Public execution verification

The public matrix passed 163 assertions on the frozen macOS frontend SHA-256 `18ef7c70d06aaa2aafd9c74200a06a4475d1f9ea69c3e373e985b6bbca3c2e47` against the retained Go entry. The fixture held an exact private graph publication under the normal Original. Direct run, run-many, affected from explicit files and from actual Git inventory, empty affected, failing task, and SIGINT all reached the expected terminal status. Real child scripts observed identical argument arrays with spaces and Unicode, working directories, dependency-first order and both output streams. Every candidate used exactly one native planning phase. The issued Bun oracle suite passed 13 tests and 351 assertions using the same immutable worker.

The interleaved comparison against earlier frontend SHA-256 `3f9904e79977c62767ed5a6bb84ffa0b5b97bd8557d178bbf6c65dfa16c7d653` passed 481 assertions. The same private graph artifacts and process harness supplied both binaries, with starting order alternated. Values are median milliseconds over three samples per binary, with the observed range in parentheses.

| Public operation | Prior worker phases | One native phase | Prior public wall | Candidate public wall |
| --- | ---: | ---: | ---: | ---: |
| Direct run | 12.3 (9.8–14.7) | 11.3 (9.8–27.9) | 791.8 (752.5–1,198.0) | 934.4 (663.2–1,941.2) |
| Run-many | 49.5 (48.7–52.9) | 8.7 (7.4–8.9) | 737.6 (680.9–826.2) | 692.8 (677.6–699.2) |
| Affected with explicit files | 15.5 (15.2–23.9) | 17.8 (17.1–20.8) | 563.3 (548.1–619.8) | 531.5 (530.5–577.2) |
| Affected with Git inventory | 12.2 (12.1–14.6) | 6.4 (6.0–6.5) | 589.1 (520.9–607.0) | 561.6 (520.7–606.3) |
| Empty affected | 17.5 (7.8–183.9) | 7.1 (7.1–36.8) | 587.9 (524.2–1,470.5) | 668.1 (497.1–1,294.9) |

Run-many and Git-affected show a repeatable reduction in planning time at fixture scale. Direct, explicit-file, and empty timings vary with this host load, including an increase in the explicit-file planning median and direct and empty wall medians. These samples cover the admitted graph and execution path on macOS. Remote scheduling, first graph admission, whole-checkout workload, and Windows runtime performance were outside the timed comparison.

The public probe is [the existing Original graph fixture](verify-public-input-fixture.ts), with `SEMIO_PROOF_NATIVE_EXECUTION_TABLE=paired`, the two frozen Rust frontends, the retained Go entry, and the declared private directory partition under a normal 768 MiB host admission.
