# Single-member Cargo workspace test ownership

A real public dry run on a virtual workspace containing one package successfully selected its nested library test by starting the retained TypeScript planner. The Rust fast path required at least two resolved packages even though the same workspace evidence proves ownership with one. The new selector admits any nonempty resolved package set. Its existing bounds, source observations, ambiguity and feature conditions still apply.

The new neutral fixture has one nested library test module, one integration-test helper and one source file outside both harnesses. The previous native implementation failed on the first input. The changed native implementation passes all three, and Cargo independently compiled both test executables and listed the expected tests. Native shared-workspace regression checks also passed. The baseline public binary selected the library correctly in English and German through the previous route. The integrated public binary (1f5f542085aa) then selected the same command through Rust in English and German, with the binary digest checked before and after. The isolated invocations took 55.2 and 39.7 ms. These results cover planning; actual Cargo execution also has scheduling, cancellation and receipt publication requirements.

[Prior native failure](🗑️generated/routes/cargo-single-red.log) · [Native selections](🗑️generated/routes/cargo-single-green.log) · [Cargo harness oracle](verify-single-member-cargo.py) · [Bilingual public comparator](verify-cargo-single-workspace.py)


## Feature-gated targets

The portable fixture now also has a declared integration target with a required feature and a helper included from that target. The retained TypeScript selector and single-package Rust fast path both previously reported an unconditional match on the target. Both regression checks failed before the patch. The Rust fast path now delegates required-feature selection to its workspace evidence, and the retained selector and reverse index carry the same conditional ownership. Real Cargo showed both test names absent without the feature and present when it was enabled. All five cases matched both compiled configurations. The scoped retained suite passed six tests and 120 assertions, and all three native runner suites passed. The full retained suite’s whole-checkout Python oracle was interrupted under memory pressure; it is independently repeatable. This fix follows the integrated public build above.

[Compiled oracle](🗑️generated/routes/cargo-required-oracle.log) · [Retained tests](🗑️generated/routes/cargo-required-pinned.log) · [Native tests](🗑️generated/routes/cargo-required-rust-green.log)
