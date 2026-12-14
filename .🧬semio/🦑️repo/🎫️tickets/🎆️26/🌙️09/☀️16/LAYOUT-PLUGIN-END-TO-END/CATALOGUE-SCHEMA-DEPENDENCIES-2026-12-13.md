# Catalogue schema dependency audit — 2026-12-13

The Layout canvas transport Draft-07 schema declares symmetric `dependencies` between `worldX` and `worldY`. The `drop-half-world` fixture expects rejection. Ajv independently rejected the half-coordinate value and accepted neither and both in `20261213T003402916Z-85061-q42o5v`. The owned TypeScript subset compiler ignored the keyword, which caused the actual mounted suite to fail before the Ajv assertion. This was a framework validator gap, not a bad Layout fixture.

A shared neutral fixture now covers both property-dependency directions, neither/both controls, and a schema dependency with accepted, missing and invalid values. The test failed before the change (`20261213T003434115Z-85771-n87eqn`) and passed after it (`20261213T003502079Z-86430-elnjww`, one test and 16 assertions), comparing every case to Ajv. The compiler now evaluates Draft-07 property and schema dependencies.

The Rust owned validator already checks both forms at `✅️validator/🔨️compile/🦀️.rs:78` and `✅️validator/🔎️validate/🦀️.rs:181`. A same-fixture Rust law was added in `✅️validator/🧪️tests/🔬️unit/🦀️.rs`; it is not compiled or run. The composition rerun belongs to the coordinating owner and was not duplicated here.

The shared fixture also passed the real Rust validator. The first attempt selected the outer workspace, which does not own the Rust test target. Running the managed Cargo test with the validator's explicit manifest selected its framework workspace and passed the focused law in `20261213T004718859Z-954-razczd`. The user-facing mounted DOM catalogue suite had already passed all 25 cases after the TypeScript repair.

## Restored dropped world-coordinate contract

The genuine current test-file run reported 19/25 because the live drop schema no longer admitted `worldX` or `worldY`; the independent schema validator refused the actual mounted drop envelopes. The live schema and Native 0023 cut had identical SHA-256 `06e7123e8eaffa70c395fccf80e30e77c6d8527dc676cbae88de8f4fc8f06fe4`. The exact previously retained schema in `.cache/f/lost/1796981881527-000038-g1-server` contained optional numeric world coordinates with mutual Draft-07 dependencies. Restoring those fields produced a document structurally equal to that retained schema, retaining the closed branch and refusal of a single unpaired coordinate.

The requested ordinary `repo test-file --json` replay `20261213T123107620Z-73646-ctcukp` passed **25/25**, terminal exit 0, on snapshot `3b2f2bf8b193`. Its owner verified all 126,735 used files remained unchanged on the live tree. This establishes the mounted DOM catalogue transport and schema assertions; it does not claim signed-Hub or Native product acceptance.
