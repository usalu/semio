# 13: doubled curve points

**Changed.** `polyline_wire_fit_sync` and `smooth_curve_fit_sync` (`⚙️engine/🧱️primitive-and-curve-constructors`) use repeated neighbouring points once and report `curve.repeated-points-merged` with the count. The plain `*_sync` forms wrap them. A smooth curve returns one parameter per distinct point. All points coincident stays refused. Interpolation was already repaired. Fixture, Rust test, three.js oracle.

**Not wired.** The retained flow polyline (`🛤️polygon-wire-publication`), generation3d `brep.curve.polyline`, `interpolate`, `approximate` (own `coincide` checks) and CAD's `RepeatedPoint` check still refuse.

**Wiring to the notice contract.** `00-result-notices` was not there: the reports of polyline, smooth and interpolate reach no host output.

**Needs a verdict.** `semio-framework-3d-brep-engine` tests and the constructors `🟦️.ts` (not run).
