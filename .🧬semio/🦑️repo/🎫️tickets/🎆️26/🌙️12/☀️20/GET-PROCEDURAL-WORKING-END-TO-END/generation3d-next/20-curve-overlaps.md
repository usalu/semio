# 20: curve overlaps and unresolved contact

**Changed.** General (spline) curve/curve: a coinciding stretch is an overlap interval; past `MAX_VISITS` the hits found plus unresolved intervals are returned. `intersect_curve_curve` returns `CurveContacts`; the kernel returns `CurveCurveReport` (points, overlaps, unresolved, achieved tolerance) with `notices()` (`CurveContactNotice`, English and German). Stacks on 19.

**Still refused.** Coincident lines and conics on the analytic path (`intersect_original_curve_curve`, "infinitely many intersections"), outside this entry's cited lines; same rule violation, pinned by flow fixtures.

**Open: wiring.** No flow operator calls the general path (`brep.intersect.curveCurve` uses the analytic one), so nothing is silent today; `CurveCurveReport::notices()` belongs on the `00` contract once a consumer exists.

**Verdict needed.** Rust: `-representation`, `-intersect` (curve-curve tests; the `1e-11` case runs the whole visit budget, check its runtime), `-kernel-contract`, `-engine`. TS: curve-curve oracle.
