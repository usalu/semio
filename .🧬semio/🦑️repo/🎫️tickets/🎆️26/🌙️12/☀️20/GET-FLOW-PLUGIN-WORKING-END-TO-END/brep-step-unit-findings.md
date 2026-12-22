# Flow BREP STEP Unit

The active retained Flow build failed with Rust E0061 at `〰️analytic-curves/🦀️.rs`: `StepWrite::new` now requires an explicit `StepLengthUnit`. Flow's existing synchronous `brep.io.exportStep` path calls `export_step`, whose authored STEP writer uses `.MILLI.`; the retained writer's pre-existing default header likewise declared millimetres. The independent certified-session delivery chooses metres for its separate caller, so it was not treated as the Flow operator's default.

The Flow retained export now supplies `StepLengthUnit::Millimetres`. The existing language-neutral box/prism/orthogonal STEP exchange fixture names `.MILLI.`, and the actual funded operator round-trip test checks its output using the STEP owner's existing Python/SQLite unit oracle. Both modified Rust sources passed parser-only validation, and the oracle include path exists. Neither the new operator assertion nor Cargo compilation has run yet; the coordinator owns the restarted producer.
