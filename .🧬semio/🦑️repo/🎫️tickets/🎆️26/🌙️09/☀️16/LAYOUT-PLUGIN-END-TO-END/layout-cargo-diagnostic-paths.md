# Cargo diagnostic paths and sealed Layout retries

The managed browser run printed a genuine notice-table compiler error from a framework crate outside the nested Cargo workspace. Its failure observer joined the repository-relative Rust span to the Cargo directory. The resulting `🌎️hub/🧰️framework/…` path had never existed. Treating that path as vanished caused a false source-drift retry. The same shape also appeared for the Store schema derive diagnostic.

The observer now uses in-repository Cargo manifest and target locations to recognize repository-relative spans. A compiler target and files under its external source directory resolve from the repository root. Cargo-workspace-relative spans, package-version remaps, expansions and foreign-source filtering keep their existing handling. Existing and vanished sources still yield distinct outcomes.

Two new cases reproduced the bad path before the fix. The transition suite then passed 48 tests with 199 assertions. Two adjacent component-pass cases passed for changed inputs and macro call-site normalization. The scheduled compile was not restarted. Its prior cut reported the already fixed notice-table error and entered the final managed capture, which is currently live.
