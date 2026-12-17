# Sourcing domain recheck, December 15

The December 14 Rust suite report records passing curation tests except `editor_commands`, plus passing beams, slabs, windows, composition surface and descriptor tests. Curation and composition Wasm compiled. Its reported editor command errors concerned host receipt types and lanes. The current sourcing Rust tree no longer references `HostReceipt`, `HostCancel`, or `accept_host_document`; the restock tests include a shared JSON fixture for duplicate kind identifiers. This static observation does not establish that the current editor commands compile or run.

No new Rust run was submitted because the current sourcing launch was waiting for memory admission. A fresh managed test of the current editor commands and the remaining suites is still needed.

## Current managed run

`repo cargo --store=shared --configuration=prototype --parallelism=1 -- test --manifest-path <curation/Cargo.toml> -p semio-s-artifact-sourcing-curation-editor-tests --test editor_commands --locked` entered Cargo after a 265-second capacity wait. The broker grew its job tokens to 10 within the 2.2 GiB compiler budget. The target covers add, document load, availability filtering, and restock laws. It is compiling cold dependencies; no verdict is available yet.

The managed invocation was cancelled gracefully at the coordinator’s request to free capacity for the Sourcing hub compile. It exited 130 before reaching the test; its 2244 MB reservation and PID 61464 disappeared from `repo capacity status`. Its compiled units remain in the managed cache. Resume the same command after the hub link; there is no current test verdict.

## December 16 retry

The same managed shared Cargo command was resubmitted as session 33913, log `.cache/f/runs/20261215T230408241Z-3367-anw9ex/output.log`. Source producers were rechecked. The broker chose LRU lane `p38fb86` instead of the prior `p2b137`; the documented CLI provides shared-cache selection but no existing-lane selector. At 195 seconds it remains queued for capacity; no Rust test verdict yet.


The resumed managed Rust `editor_commands` run `20261215T230408241Z-3367-anw9ex` was gracefully interrupted (exit 130) while compiling framework dependencies, before its test binary ran, to release capacity for the priority live browser worker diagnostic. Its managed log and shared warm cache remain; it has no test verdict.
