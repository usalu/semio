# 〰️ Curves: trim, join, split, extend (patches 110–113)

Existed: `brep.curve.trim` (fractions, refused reversed/outside ranges) and `brep.curve.join` (given order only). Missing: split, extend.

- 110 trim: clamps to the curve, swaps a reversed range, wraps on closed curves; `staged::noticed`; fixtures gain a `notices` expectation.
- 111 join: orders curves given out of order (`curve.join.reordered`); gaps still refuse.
- 112 split: new `brep.curve.split` (`curve`, `at` fractions) → `curves`.
- 113 extend: new `brep.curve.extend` (`curve`, `start`, `end` lengths); lines and conics run on, splines get a tangent line.

Verdict needed (nothing compiled): flow brep extension tests `🧭️modelling`, whole-ports and channel laws; `bun test ✂️original-curve-edits.test.ts` (passed under Node's runner with a shim).

Reviewer: check `Frame3::from_x_z` handedness keeps the extended arc running forward; `param_at_length` on elliptic edges over ranges beyond 2π; `$notices` survives `StagedJob`'s retained output writer; join ordering when three curves meet in one point. Known limit: a trimmed single ellipse arc is stored as a spline, so extending it gives a tangent line (with notice).

## 115 extend on carrier

Trimmed circle, ellipse and helix splines are recognised (`〽️paths/🧭️carriers`) and run on along the carrier; closed ones stop at one turn (`curve.extend.fullCircle`). Free splines keep the tangent line, or with `smooth` an osculating-circle arc (`curve.extend.curvature`). This replaces the limit above. Reviewer: conic-fit conditioning on very short arcs (falls back to the tangent), helix fit tolerance, any rebase onto 114.
