# BRep erasable TypeScript and fixture validation

The Sampler now declares and assigns its `halfSpace` field explicitly, preserving its optional immutable value without a constructor parameter property. The BRep conformance tests now pass fixture curve data through the actual `decodePayload` validator after removing the neutral fixture’s `parameter` and `expected` oracle metadata, instead of asserting an incompatible JSON-inferred tuple type. Existing test cases remain in place.

The BRep and cylinder suites passed 16 tests and 1,290 assertions (`20261230T061237318Z-86940-b10e5z`). Scoped TypeScript with the root `strict`, `isolatedModules`, `erasableSyntaxOnly`, module resolution, target, libraries and related compiler flags passed (`20261230T061252694Z-90850-0btuxl`). This does not constitute a full renderer typecheck or mounted rendering proof; separately owned host-port diagnostics from the original wider run remain outside this check.
