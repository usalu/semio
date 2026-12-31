# Multiple disk section audit

The sorted crossing arcs and wrap-around connect each stock arc to the next tool arc through a shared analytic point. Pairwise disjoint cutters yield one outer loop and one hole per contained cutter. Very small intervals that cannot be represented, tangencies, and ambiguous intersections decline refinement.

Conic sampling retains offscreen x/y portions, preserving loop connectivity. Near-plane or control-hull failure declines refinement and leaves the coarse section. The cavity wiring also declines refinement for unmatched or ambiguous loops.

Pairwise disjointness takes quadratic work with cooperative yields. Overlapping cutters outside the stock are conservatively rejected, and matching declines loops with more than one million pairwise comparisons; both limit refinement coverage.

The multiple-disk routine accepts plane offsets up to tolerance, but computes its intersection direction in 3D while sampling arcs in the section plane. This can move an analytic join off its sampled circle by a tolerance-scale amount. The current cavity wiring projects each center into the section plane, limiting this to floating-point rounding in that route.
