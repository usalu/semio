# Prepared scene selection and inactive mattes

Scene framing, selection handles and cached point, rectangle, crossing and lasso picks previously ignored mask scopes when all matte members were hidden or had zero opacity. The underlying content could be selected and included in framing despite rendering transparent. Run 20261230T172304324Z-62820-a8cu1b reproduced a phantom point hit where a Sharp mask oracle was transparent.

TypeScript and Rust view and query code now register each matte scope even when it contributes no visible bounds. Empty scopes retain an empty sentinel; active members union their bounds without losing previous members. Point tests do not search inactive geometry. Mixed hidden and visible matte members still select and frame the visible content. The query keeps one-node work increments and uses the existing shared inactive-matte fixture.

The combined TypeScript scene view and query suites passed 16 tests and 88,693 assertions in run 20261230T172446717Z-10779-4adpf7. The focused case compares visibility with independent Sharp output and checks point, both rectangle modes, lasso, cached and uncached selection bounds and framing. A focused follow-up at grants 1, 7 and 4096 passed in 20261230T172544186Z-40916-1qld3l. A matching native fixture test was authored but has not run due to host capacity.
