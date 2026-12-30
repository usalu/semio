# 19: evaluation outside the domain and at cusps

**Changed.** Finite parameters outside the domain wrap (periodic) or clamp; at a vanishing derivative `curve_tangent` returns the one-sided tangent. Kernel result: `(value, Option<EvaluationAdjustment>)` (code, English, German, parameters used) in the representation contract, through engine, `BrepKernel` trait and session core. `EvaluationRefusal::OutsideDomain` removed. Still refused: non-finite input, zero-length curve.

**Open: wiring.** `00-result-notices.patch` did not exist, so the flow extension drops the adjustment (`_` / `.0`). Until wired, these outputs adjust silently; wire them or hold this patch: `brep.eval.curvePoint`, `curveTangent`, `curveCurvature`, `surfPoint`, `surfNormal`, both in `🧲️features-…` `evaluate` and in `〰️analytic-curves` `query`.

**Verdict needed.** Rust: `semio-framework-3d-brep-representation`, `-intersect`, `-kernel-contract`, `-engine`, session core, flow brep (+ its unit tests). TS: `intersection-evaluation-and-measure/🧪️tests` oracle.
