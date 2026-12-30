# Oblique cylinder intersection

The engine now accepts oblique boxes only when an outward-rounded axis-aligned enclosure proves the entire rotated box strictly inside the cylinder, or proves the enclosure strictly separated radially or axially. It returns the full box volume or zero respectively. Crossing and uncertain boundary cases return `None`; no polygon approximation is reported as exact. The enclosure is conservative relative to the engine’s snapped floating-point rotation matrix and the input values, with each multiply, addition and subtraction enlarged by one representable float. Squared radial bounds are enlarged similarly; overflow returns `None`. The returned contained volume follows the engine’s existing rigid-box volume convention and ordinary f64 multiplication; it is not an interval-certified volume or an assertion of exact real arithmetic. The bounds are deliberately coarse: an actual contained rotated box can still be unresolved. Exact tangencies also remain unresolved.

The language-neutral fixture includes contained, radially separated, height separated, partial, and uncertain boundary cases. The actual engine source linked into the standalone harness passed both tests. The independent polygon-clipping library oracle confirms all three decidable cases for z-axis rotation (4,096-sided inscribed circle). This checks the selected fixture cases, not the numerical proof for arbitrary floating-point values; native full engine test remains pending capacity.

## Partial-overlap enclosure experiment

For an n-sided prism with an inscribed regular cross-section and a concentric circumscribed cross-section, the exact-real worst-case difference between their intersection volumes with any box is at most `h * n * r² * (tan(pi/n) - sin(2*pi/n)/2)`. This is a geometry bound, not a floating-point certificate. In the retained Python probe, a unit-height square rotated 45 degrees partially overlaps a unit cylinder; lower and upper polygon-clipping volumes and whole-prism widths are:

| sides | observed width | global width | single Python run |
| ---: | ---: | ---: | ---: |
| 64 | 0.00207 | 0.00757 | 0.49 ms |
| 256 | 0.000128 | 0.000473 | 1.11 ms |
| 1024 | 0.00000798 | 0.0000296 | 5.18 ms |
| 4096 | 0.000000499 | 0.00000185 | 21.41 ms |

Timings include polygon construction and 2D clipping on this host and are not estimates of 3D production clipping. The widths scale with r²h, and even a narrow interval can straddle a rounding boundary. The probe uses ordinary binary64 trigonometry and clipping, so its outputs do not establish numerical enclosures. A safe next design is an explicit bounded-result API with outward-rounded polyhedron intersection, precision/cost limits and an unresolved status; certify trigonometric polygon construction and all clipping arithmetic, then round only when both endpoint images agree. General tilted boxes require 3D clipping, not this 2D timing. No partial-overlap API was added.


## Bounded partial preview

The spatial root now exposes `box_inside_cylinder_bounds` and its cancellable `_controlled` variant, returning an inclusive lower/upper volume, classified cell count and cancellation flag. The existing scalar function is unchanged. The new path partitions the box into dyadic cells in its local frame, uses outward-rounded interval arithmetic to enclose each transformed cell, and classifies only provably inside or outside cells. Unclassified and unvisited cells contribute only to the upper bound. Cell volume accounts for an interval enclosure of the determinant of the engine snapped f64 transform, rather than assuming it is exactly one. The upper bound is also capped by the box volume and by the cylinder bound `22/7 * r²h`, outward rounded. Work is capped at 16,384 classified cells; zero budget and cancellation still return conservative coarse enclosures. Invalid input, overflow and unresolvable determinant return no bounds. The guarantee is relative to the snapped f64 matrix and assumes IEEE-754 round-to-nearest basic operations; it is not a formal numerical proof or an assertion about an ideal unrounded quaternion rotation.

An optimized standalone Rust harness linked the actual geometry source and checked budgets 0, 1, 256 and 4096 plus cancellation on analytic quarter-cylinder, tilted half-cylinder and separated fixtures. At 256 classified cells it returned [0.427734375, 0.52265625] for a reference 0.471238898 and [0.28125, 3.142857143] for a reference 1.570796327; the latter remains very coarse. One hundred calls averaged approximately 0.03–0.06 ms per 256-cell case on this host; this is neither a percentile nor end-to-end UI latency. The independent polygon-clipping library calculated 0.471238713 for the quarter case using an inscribed 4096-gon, within 1.85e-7 of the analytic value. A separate Python binary64 model reproduced the tested enclosure. The full native engine suite and mounted UI are not verified.

A target-space prototype was tested separately: at 256 cells it improved the tilted case to [0.4375, 2.65625] but produced a much wider interval on the quarter case and would add complexity and work. It was not included. Native performance and interval sharpness vary with geometry; the bounds must be displayed as a range and never as an exact scalar.
