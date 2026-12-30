# Keyboard Curve target translation

A selected Curve target previously reached the placement-only movement path, which could not parse `linear:target` and returned no edit. An exclusive target selection now translates each curve point by the requested nudge or move delta, preserving element definitions, pin distances and gap. The resulting plan is validated and committed through the existing guarded ChangeLinear mutation. Mixed target/copy selections and non-finite deltas remain no-ops.

The shared JSON fixture supplies a three-point curve and translation. An extracted actual routing and translation probe passed with a SQLite coordinate oracle, including invalid and mixed selections; its schema validator and surrounding host types are stubbed. A native regression test also covers the Nudge dispatch but was not run here. Native/browser integration remains unverified.
