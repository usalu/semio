# 121: corner of variable fillets

Found: only the "smaller radius" rule of patch 14; no setback code.

Done: where three edges all start (or all end) at a vertex, between planar faces, with one station/length ratio (cube corner), radii are kept and the corner is the common ball bounded by three small circles (tangent to all blends, exact; sphere p-curves fitted and certified). No notice, nothing is adjusted. Otherwise the old rule and `blend.variable-shared-corner` notice. Also gives r0 = r1 corners a sphere instead of falling into the chamfer-plane branch. Law: engine `⚖️variable-corner`.

Nothing compiled or run.

Important limit: a stock box builds its edges as rings, so **every box vertex has mixed directions and keeps the old behaviour**. The law turns edges around in the body to get a qualifying corner. Few real solids qualify.

Reviewer, check: `shares_ball` conditions; sphere p-curve tolerance in `blend_pcurve`; the edge flip in the test (v0/v1, range, forward, prange) stays valid; `FIT` scaling keeps the common ball; far-end conic trims.

Unsupported: mixed directions or unequal lengths/angles (needs a freeform G1 setback surface, not built), two-of-three edges, per-edge constant radii (no input exists; the torus corner for them is not built), chamfers.
