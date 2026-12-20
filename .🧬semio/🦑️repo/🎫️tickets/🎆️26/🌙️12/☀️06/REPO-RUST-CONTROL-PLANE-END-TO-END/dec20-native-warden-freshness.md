# Native Compiler Broker Warden Freshness

A native compiler broker now remembers every fresh Warden publication it accepts. A current publication created just before the broker starts is enough to establish the observation. In the previous code that publication influenced the current admission without updating the freshness state. If it disappeared or aged past the Warden window before another publication arrived, the production scheduler returned to cold bootstrap and could run a waiting paid compiler unit.

After any accepted publication, a missing, invalid, expired, future or regressing sample holds new broker admissions with the existing `warden` reason. A valid sample at least as recent as the last accepted publication recovers through the normal guard/danger/swap logic. A broker that has never accepted a fresh sample still uses the existing cold bootstrap behavior. A launch without configured Warden-backed holds follows the existing non-Warden path. Neither the host reservation nor compiler concurrency policy was changed.

The older audit's claim that swap-out is absent is superseded. The production Warden reader converts `host.swapOutMegabytesPerSecond` to bytes per second and passes it into the existing physical availability law. The native scheduler regression now exercises a genuinely fresh publication from before broker start, disappearance, held excessive swap and recovery at the existing boundary. It replaces a stale test that referenced the removed `effective_warden` helper.

- [Freshness monitor](/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/🛤️native/🛰️broker/🛡️warden/🦀️.rs:9)
- [Physical Warden JSON observation and swap conversion](/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/🛤️native/🛰️broker/🦀️.rs:486)
- [Actual native admission checks](/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/🛤️native/🛰️broker/🦀️.rs:623)
- [Real broker regression](/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/🛤️native/🛰️broker/🧪️tests/🦀️.rs:353)

The new independent SQLite fixture went red under the previous state rule for both disappearance and expiry of the already accepted pre-start sample. It passed all 13 rows under the corrected rule. Rustfmt parsed the three edited Rust files through Repo. Cargo and native tests were kept out of this run.

The next independent memory boundary is the native Warden state read, which still loads and parses the whole file under the broker scheduling lock, including scheduling passes with no admission candidates. The established TypeScript recovery reader uses a 1 MiB bound. A future native change can reuse a closed bounded state reader and skip redundant polls without treating unreadable state as calm after observation. This slice adds no new telemetry reader or Warden lifecycle owner.

- [SQLite fixture oracle](/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/🛤️native/🛰️broker/🧪️tests/🐍️warden-oracle.py)
- [Existing bounded recovery read](/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🤝️recovery/🟦️.ts:103)
