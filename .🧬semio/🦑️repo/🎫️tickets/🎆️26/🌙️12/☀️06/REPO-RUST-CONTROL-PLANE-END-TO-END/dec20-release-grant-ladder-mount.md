# Release Compiler Grant Ladder Mount

The signed installer run `20261220T094116374Z-50864-0bv65r` used source cut `5147620421a54515a6d5fc730789266ae3c8d2687fbf529e49a6b97d51695d4f` and reached the native `semio-framework-capacity-ledger` crate and failed with one compiler error. At terminal line 23483, rustc reported E0433 for `grant_ladder::Reader` at roster line 51. The live crate root still mounted the roster and omitted the existing ladder reader. The ladder's source and its existing filesystem dependency remained present.

The crate root now publicly mounts its existing `🧗️ladder/🦀️.rs` source before the roster. A public mount is required because the native status reader addresses it as `semio_framework_capacity_ledger::grant_ladder::Reader`. The locked roster and native status keep the same projection methods and existing custody checks. No change was required to the reader, package manifest, lockfile, status callers or receipt fields.

- [Restored public crate mount](/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/🦀️.rs:260)
- [Locked roster call](/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/📂️roster/🦀️.rs:51)
- [Native status call](/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/📖️status/🦀️.rs:133)
- [Frozen compiler diagnostic](/Users/ueli/Documents/semio/.cache/f/runs/20261220T094116374Z-50864-0bv65r/output.log:23483)

The gated focused ladder Bun test passed all 38 assertions, with the independent SQLite projection in the same suite. Rustfmt parsed the live crate root, roster, ladder and native status source. The frozen run emitted one compiler error for capacity-ledger and no second error for that crate. Rust typechecking and a new signed install were left to the existing managed retry owner. The frozen failed run cannot pick up the corrected live module mount.
