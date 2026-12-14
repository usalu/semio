# Native Cargo Boundary Mount

The managed installer compiled 563 artifact messages and failed in repo-cli because its Cargo command references `limits::boundary` but the existing complete native boundary module was not mounted by the limits command crate. That module is now mounted publicly in its intended owner, using the existing crates, report and Rust closure helpers. Its `admit` signature and verdict match the caller.

The existing cross-language boundary suite passed four tests / 107 assertions including the independent Python oracle. `repo limits` passed. The production Rust source parser measured the command closure at 13 authored files, 119,209 bytes and 2,090 active lines plus 54,007 embedded bytes. Rust compilation remains pending.
