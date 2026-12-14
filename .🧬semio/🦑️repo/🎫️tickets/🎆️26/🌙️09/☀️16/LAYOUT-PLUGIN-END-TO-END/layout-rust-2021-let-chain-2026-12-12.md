# Layout Rust 2021 Let Chain

The retained command factory used a Rust 2024 let-chain in SetActivePage, blocking the Editor's Rust 2021 parser. Replaced it with nested conditions preserving short-circuit order, the owner mutation, error propagation, and the Pending return.

The reported failing preflight run was `20261212T085818155Z-63922-ooxk4t`. After the change, `layout-rust-edition-preflight.ts .` passed for all four default Editor files using Rust 2021 and nightly-2026-07-20 (run `20261212T085926199Z-64874-kpb6ka`). The neighboring `layout-cancellation-preflight.ts .` passed with 34 migrated commands and 34 matching proofs, no missing or unexpected entries (run `20261212T085939685Z-65059-tcqne1`). These checks establish parsing and cancellation roster consistency; they do not compile or exercise the command's runtime behavior.
