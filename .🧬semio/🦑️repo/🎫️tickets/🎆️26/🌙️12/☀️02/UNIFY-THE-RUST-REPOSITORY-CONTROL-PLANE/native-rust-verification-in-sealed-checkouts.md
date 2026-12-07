# Native Rust verification in sealed checkouts

The canonical macOS repository binary from checkout seal `3295c7fcadc494dd4865acb67d7fbb0adcb1e2aa6e5b3d2a6a8596b2f88572c6` sent `tools verify rust` through the retained runtime and exited 2 with the bilingual registry handoff refusal when `SEMIO_WORKSPACE_ROOT` selected its own held source. The same binary could report capacity through its native handler on that checkout. On the live checkout it returned the correct Rust result through Bun, including the running Bun footer and captured build-source work.

The real checkout and the live tree both expose the same immutable neutral consumer image through `node_modules`. The image's receipt records the neutral consumer directory and contains no binding for either checkout's physical directory. The shipped workspace observer returned `Ok(None)` on both. The tool registry and the precise Rust tool setup row matched on both. The row chooses the registered Rustup `tool-query` / `script` capacity class. For these read-only version probes, no child evaluates or resolves JavaScript workspace dependencies.

The report schema declares Rust and Rustup as the namespace-independent verification rows. An invocation can omit workspace preparation only when its admitted selection is nonempty and every row is both in that declaration and an exact typed Rustup probe. Mixed and default selections still require the JavaScript workspace namespace. Registry trust, physical gate admission, pinned tool lookup, cancellation and scoped process ownership remain in the native command. The source change also records the reached planning stage under the existing opt-in CLI profiler.

The first focused linker was using older Cargo capacity libraries. A binary extraction identified the current authored schema plus five different embedded protocol copies in the attempted executable. The traced result stopped in capacity admission before namespace evaluation. The published 3295 binary contains five protocol copies matching its held schema. The linked candidate for public verification takes capacity dependencies from the exact published Cargo lane `qe34e0d`, matching each direct artifact to its recorded crate fingerprint.

The focused Mach-O candidate `092fedf1b84c1904c949d09ca1cf4ae43d2f965a1091303307070db587a19aba` then linked using the exact 3295 Cargo dependency records, including split metadata and the installed SDK 26.5 supported by the pinned LLVM linker. All six embedded host-capacity schemas matched the authored declaration. Native capacity status succeeded on the live and held roots, and direct default-host verification still declined at admission. The exact Rust ledger API confirmed the running default store did not declare the exclusive native writer protocol. No mutation was performed against that shared store.

With a separate capacity ledger initialized by the exact Rust crate and passed to each child through the public capacity-directory selection, the deployed baseline still refused the sealed tool invocation in English and German. The patched candidate exited 0 in both languages and verified `nightly-2026-07-20` using the pinned Rustup installation. It produced native plan and probe markers without entering Bun or capturing sources. The first English invocation took 188.4 ms including initial process launch and real admission. The German invocation took 59.4 ms. A mixed Rust+Bun request stopped at workspace preparation with the original refusal and never entered its probe. Afterward the capacity ledger had an empty queue and no grants. The same driver passed with exact held successor source `4068643389582872210ee4e422af8b334610df97fce2b80b10a754632772e2ae`.

- [Physical verdicts on 3295](🗑️generated/routes/focused-sealed-rust-verify-admitted-proof.jsonl)
- [Physical verdicts on 4068](🗑️generated/routes/focused-4068-rust-verify-admitted-proof.jsonl)
- [Native ledger recognition and fixture initialization](🗑️generated/routes/focused-sealed-rust-verify-ledger-fixture.log)
- [Live proof of ticket-only run history](🗑️generated/routes/sealed-rust-verify-short-state-live.json)

The standalone driver now requires an explicit ticket output directory for run history. The machine-state grammar accepts at most 120 UTF-16 code units in the declared path. The driver places a 119-unit lexical alias at the ticket root, writes the physical history under generated output, and removes the alias afterward. A live preflight matched the public native child PID to the record in that generated directory. The sealed driver asserts that the held checkout's existing history roster did not change.


The bilingual neutral vectors cover Rust and Rustup, repeated explicit rows, Rust with Bun, Rustup with Node addon, default group, and an unknown row. The schema oracle in JavaScript uses Ajv and verifies each declared independent row has the authored Rustup locator. All 10 native report tests and all 8 Bun report tests passed, with 81 Bun assertions. The public driver verifies the held checkout's complete digest and compares the published baseline and candidate from both live and sealed working directories.

- [Language-neutral namespace vectors](../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧰️tool-setup/📋️report/🧪️tests/namespace-selection.json)
- [Sealed public verification driver](verify-rust-sealed-checkout.py)
- [Bun report and Ajv oracle](🗑️generated/routes/focused-sealed-rust-verify-report-oracle.log)
- [Rust report tests](🗑️generated/routes/focused-sealed-rust-verify-contract.log)
