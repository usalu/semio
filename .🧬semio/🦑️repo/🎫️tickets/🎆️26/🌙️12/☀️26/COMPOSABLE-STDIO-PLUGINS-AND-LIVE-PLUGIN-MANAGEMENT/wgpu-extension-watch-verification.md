# WGPU extension discovery and package admission

## Browser and shell behavior

- The browser mounts one Store stream listener after readiness when the same-origin install endpoint acknowledges `HEAD`. It shares the page's stream channel and releases its subscription when the mount retires. A snapshot wakes the current renderer worker. The shell reads the authoritative Store listing before changing programs, so delayed stream frames carry no admission authority.
- The shell validates the full roster before applying it, keeps an admitted program for an unchanged record, and attempts each independent install or retirement even when another owner fails. A failed retirement preserves the extension's ownership. An unowned projection cannot retire a different resident plugin. Successful changes update dock tabs and contributions within the running shell.
- The Store, the WGPU Worker and the Rust shell now agree on the complete localized label matrix. The older Worker bundle refused the localized record during the Chromium probe. The rebuilt Worker accepted it and preserved exact-generation staging, refusal, cancellation, replacement and retirement. Marketplace text resolves the active terminology and language.
- The package producer now preserves the full ordered dependency pins from the verified descriptor plus the separate topic and artifact contribution fields. Both archive readers require the JSON and semantic Pack descriptor forms and the canonical compiler receipt, and check the package's exact identity, host, labels, pins and contributions against them. Native activation preserves the verified descriptor manifest. A shared manifest, descriptor and minimal component fixture exercises the authored `semio-artifacts` tag.
- The Store emits complete epoch and revision snapshots, and React keeps the announced generation through its queue, acquisition and commit. Source-owned extension announcements still use the separate source build stream. Actual Store and React effect proofs verified independent rapid installs, two generations sharing a timestamp, stale snapshot rejection and a disconnected uninstall.

## Current evidence

- The WGPU mount watch passed an actual loopback WebSocket exchange using the production stream multiplexer. The proof covers missing Store admission, the opening snapshot, a changed roster, reconnection after a missed withdrawal, and explicit teardown. It exercises the page watch and stream without a compiled renderer Wasm.
- The Chromium fixture ran the declared Worker and validated the localized record and staged extension lifecycle. Worker SHA-256 `0bf39a6756a2fb0436bafc1b96d56e576fcd441fb48ecb767dc366d06a35b153`. It accepted canonical descriptors and receipts, and did not open a guest actor.
- Seventeen registered install tests, 13 authored Store, receipt and WGPU-watch cases, the React route probe, actual browser materialization and five SQLite-backed custody cases passed. The full browser bundle built eight artifacts from 597 exact source inputs at the tested worktree state.
- The shell and native package code passed Rust syntax and source-order checks. Compiled native and browser-Wasm behavior and a mounted Play run remain unverified. React managed type-checking is queued.

## Managed publication

The earlier descriptor run `20261227T043113749Z-28465-34mt7e` ended with an exclusive graph image disk headroom check. It measured 705,212,416 available bytes against 1 GiB. A separate later graph filesystem observation found 2,178,830,336 available bytes without manual deletion. The exact replacement remains in host capacity admission, which is a separate memory gate. See [retry details](descriptor-capacity-retry.md).

The Video WASI command ended with `--locked` refusing the current Hub Cargo lock. A managed offline workspace-only lock reconciliation is queued. A broader lock regeneration was cancelled while still waiting for admission, before it could start. The earlier Wasm renderer request remains live in capacity admission.
