# Artboard Curve Neutral Oracle — December 13

`artboard-curve-neutral-cases-dec12.json` is separate from the existing six-case fixture. It uses the same top-level `{cases:[{name,document,expected}]}` shape, full single-layer drawing documents and a two-number positive maximum expected extent. Each layer has transform x=10, y=20, scaleX=2, scaleY=3, shear=1, rotation=0. The expected values are geometric artboard maxima, not extents relative to the minimum corner.

| Case | Expected maximum [x, y] |
| --- | --- |
| Cubic | [19.090169943749473, 29] |
| Quadratic | [19, 26] |
| SVG semicircular arc | [14.123105625617661, 23] |
| Polygon | [18, 32] |

`check-artboard-curve-neutral-dec12.py` checks closed-form values and independently evaluates the authored JSON through SQLite at 100,001 parameter samples per curve, plus SQLite polygon vertices. Run `20261212T230050099Z-45483-adps07` passed; the curve samples fall within 1e-8 below the analytic maxima. The arc is specifically the positive-sweep half ellipse from [2,0] to [-2,0] with rx=2, ry=1 and zero SVG rotation; it is not a general SVG arc implementation. The cubic closed form uses t=(1+sqrt(5))/4. An initial independent SQLite comparison detected an incorrect sqrt(3) derivation; it was corrected before the passing run.

For integration, feed the four documents and expected values to the real funded cursor test with an explicit floating tolerance, test completion under bounded Work, and retain separate cancellation/return checks. The current native fixture was not changed or run here. The JSON is shaped for its serde fixture but has not yet been decoded by the real DrawingSnapshot type. SQLite sampling and analytic calculations validate these cases only; they do not prove the actual cursor, arbitrary SVG arcs, or the renderer.
