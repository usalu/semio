# PDF Launcher Lane Parity Repair

13 December 2026, 22:16 UTC

The launcher build `20261213T220302730Z-6513-2pici1` passed source admission and emitted 223 distinct artifacts, then failed while compiling the capacity decision crate. Rust could not resolve the `light_lane::lend_lane` call. The live Rust module lacked that function. The TypeScript implementation and independent lane-loan fixture already defined the intended policy.

The Rust port restores the loan decision and accounts for the lane while its borrower is active. The shared light-lane fixture now recognizes a loan when a heavy request can borrow a fully idle lane. It still requires zero ordinary small-lane admissions in that case, and both language tests check the separate admission reason and trace rule. The independent Python oracle still verifies the ordinary reserved lane. The TypeScript and Python oracle suites passed all four tests in managed run `20261213T221430721Z-34933-v3z8t7` on snapshot `49a90b9df4e0`.

The exact native fixture selected successfully but the existing launcher refused the newer capacity ledger. No Rust fixture ran in `20261213T221153652Z-29004-g3i04j`. The two Rust fixtures are queued in `20261213T221548683Z-38749-sjjsy8` behind a verified activation. In the actual installer replay `20261213T221227611Z-30268-039bp9`, the previously failing capacity decision library emitted its compiler artifact. At the 22:15:34 UTC observation that run was active with 229 distinct compiler artifacts and no compiler errors observed. Activation and the full PDF browser result are pending.

The restarted pipeline ties its Cargo probe `20261213T221430699Z-34934-z9v9d9`, lock resolution `20261213T221445610Z-35548-8adbpy`, Wasm check `20261213T221512482Z-37318-3yeaab`, and capture and browser run `20261213T221524696Z-37719-fzlfyb` to that exact installation. The older chain was stopped by its failed prerequisite.

The original official recovery archive was compared against all 46 paths. Forty still match. The six changed paths are the previously recovered schema update and more recent verifier and diagnostic harness changes. A verified supplement preserves those and the five current pipeline inputs, SHA-256 `b8aa05c6157a02e74996965d8b693dffda498a2f540e7c2e0cb0a139372a5c50`. The new Rust and shared-vector files are independently backed up, SHA-256 `d3988a8bb63b01ef5e6f0cc0c2d05f4306dc0619e3d6ad28b435b3c8f1084e53`. There was no archive restoration over live files.
