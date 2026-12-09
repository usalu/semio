# Value Seed Identity Migration

Native seed call sites in value decoding, snapshot staging, projection, and related tests now provide stable plan identifiers. Full and subset receiver plans have distinct identifiers. Storage tests use the same identifier for intentionally changed part counts and quotes so those checks remain independently exercised; equivalent writers use the same identifier and must continue in every profile. Foreign plans must be refused in every profile.

The focused `repo test-rust` request for the four storage template tests could not start: the installed repo binary reported `stale-binary-contract` and an automatic reinstall already in progress. No Rust test result was obtained.
