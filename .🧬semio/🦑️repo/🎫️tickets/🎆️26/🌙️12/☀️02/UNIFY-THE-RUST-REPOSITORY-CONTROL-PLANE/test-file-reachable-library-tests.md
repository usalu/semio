# Reachable Cargo Library Tests

The retained Cargo resolver walked the CLI crate's literal paths from its library root through the facade to the help module. It only recorded literal modules reached from a test-only declaration. As a result, the CLI help module's own `#[cfg(test)]` tests were invisible to the target selection.

The targeted module walk now checks the selected, physically read Rust file for its own test-only module or a `#[test]` function, using the existing Rust parser and native configuration evaluator. It preserves inherited uncertainty, leaves ordinary production files and string decoys unclaimed, and retains the broader reverse-index policy.

A shared neutral fixture reproduced both a nested literal module with `#[cfg(test)]` and a sibling file with a direct `#[test]` function. Three focused Bun and Python-oracle groups passed 57 assertions, including the production decoy and existing conditional ownership. The real public live dry run now selects library tests of `semio-framework-repo-cli` for `🧭️repo-cli/📖️help/🦀️.rs` and reports the full registered `repo cargo` selection.
