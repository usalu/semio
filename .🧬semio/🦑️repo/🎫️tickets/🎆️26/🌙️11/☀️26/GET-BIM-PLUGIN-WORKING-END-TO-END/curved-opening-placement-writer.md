# Curved Opening Placement Writer

The private `curved-opening-placement` stage widens `IfcStraightOpeningPlacementInputs.body` to `IfcOpeningPlacementHost`, which accepts either the existing straight body or a curved profile/body pair. The curved path revalidates the completed same-writer profile and body on each step and checks wall ordinal, parent placement, upward direction, source-bound point, and predecessor.

When a direction is absent, the writer now incrementally constructs and appends the canonical direction after the point frontier. A separate direction frontier preserves correct axis ordering for both reused and newly created directions. The added unit cases cover existing-direction reuse, immediate append, gap rejection, and integer overflow. These cases are staged but have not been executed in a Rust build.

The three changed files passed rustfmt syntax parsing. The prior IfcOpenShell oracle verifies the first historical curved placement and its new direction in both retained captures, but does not execute this writer. The separate opening body must consume the completed placement's verified upward direction; that adaptation is being staged independently.

The update manifest is `a9988754854cdd6815631856d809393c33c2248ad3a8c251f7297aa703776a83` against base inventory `51ee73cd5f10cd3e33fafb0b40b4c1eb0161f36b36698073481cf53fcbcefcff`.
