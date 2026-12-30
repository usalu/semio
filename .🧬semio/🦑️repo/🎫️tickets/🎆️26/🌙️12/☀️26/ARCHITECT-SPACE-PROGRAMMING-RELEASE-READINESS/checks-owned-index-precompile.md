# Owned index precompile review

Frozen native cut `401a172fdb23`: static inspection found no definite type, trait or borrow compile blocker. The validation crate uses Rust 2021; the mutable arena and donor are disjoint fields. The value/job APIs, fixture traits, address visibility and dependencies were checked against their definitions. This is not a compiler result.

The frozen builder contains an unreachable `Phase::Prepare`, a dead-code warning and possible `-D warnings` lint failure rather than a demonstrated native compile failure. The live builder removes that variant after the cut. The existing Rust test exercises ordered `Registered` results and lookup, including duplicate owners and element membership; the neutral oracle receipt is `20261229T145040523Z-8901-xnhubf`. No Rust test or compiler was run in this review.

Source cap selection: `repo limits --json` on the single live `validation-owned-index/🦀️.rs`, receipt `20261229T145441455Z-18676-sy46pz`, exit 0, `files: 1`, `crates: 1`, `near: 0`, `over: 0`; stderr says the repo selected promoted snapshot `b5d82af293c4` while background promotion ran. This is not a claim that the frozen native cut was checked by that command. The source has 215 lines and its absolute path is 199 UTF-16 units.

The caller must still check cancellation and source revision at publication after `Complete`; the builder does not publish validation results. No native recapture was requested.
