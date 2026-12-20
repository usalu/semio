# Cargo package boundary consumers

Read-only source review, 2026-12-20. The graph schema was changed by the implementation owner after [the refusal diagnosis](dec20-cargo-unit-boundary-refusal.md); no build or test was started in this review.

The actual TypeScript source admission `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🎟️admission/🟦️.ts:26-32` first selects the exact authored override by manifest, package, target and kind, refusing ambiguous overrides. For each axis it takes the minimum of that selected policy and the package's field, with an absent package field represented by Infinity. Thus the absent axis inherits the selected unit policy, not an unrestricted budget, and a present 3,600-line cap can only tighten it. Lines 74–82 apply the resolved limits when reading and counting the workspace unit. Generated-owner admission consumes the already resolved `debt.limits` rather than the partial object.

The native Cargo graph serializer `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/🛤️native/📸️capture/🕸️graph/🦀️.rs:216-232` clones this package metadata as an untyped `serde_json::Value`, or null, into the graph. That code does not deserialize or require all three fields. This is a source review, not a native execution verdict.

Native Repo Limits separately reads the per-package fields into optional values in `📚️library/🏗️build/🚧️limits/🦀️crates/🦀️.rs:84-89`. Its `🚧️boundary/🦀️.rs:77-80` reads all three mandatory fields from the repository policy, not the package metadata; that full-field read does not reject the partial package object. The search did not establish every possible external consumer, and the next retained release remains the integration proof.
