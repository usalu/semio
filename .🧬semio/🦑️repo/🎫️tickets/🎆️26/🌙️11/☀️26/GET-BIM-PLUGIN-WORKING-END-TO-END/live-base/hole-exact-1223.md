# Openings in turned plates (2026-12-23)

Patches: `hole-exact-frozen-1223.patch` (on `~/.frz/bim` as it is, with round 26) and `hole-exact-live-1223.patch` (on live after `hole-bridge-live-1223.patch`). Both `hole-bridge` patches now hold the addition of round 26 and its fixture. Not compiled.

**Cause.** The side of a line was computed with rounding. In a turned plate aligned corners are no longer exactly on one line, and the plain product had the wrong sign for 11 % of 200,000 nearly straight triples.

**Fix, in the triangulation itself:**
1. `⚖️turn`: the exact sign (plain product when it is certainly right, else six products summed without loss, no allocation). The 3D kernel has such a predicate, but in a crate above this one.
2. The bridge goes to the nearest corner that is really visible, tested against every edge, those of the openings not yet joined included. Exact signs alone left 1 to 2 wrong in 20,000. The old ray stays only for openings that touch something.

**Check** (Python with the same arithmetic): 11 kinds, 10,000 plates each, straight, any angle, round angles, moved, concave and star openings, gaps from 1e-10 to 1e-5: 0 of 110,000 wrong. Before: up to 0.9 % (L-shaped openings at round angles). All fixtures agree with Shapely in area and number of triangles.

**Touching openings stay wrong here, and more often than before** (random touching plates: 13 to 31 % straight, 41 to 52 % turned). No choice of bridge helps; they must be united first. The new framework refuses what it cannot cover; the old one says nothing. So build with this patch only together with `bodies-frozen-1223.patch`, which unites them.

Thin triangles of about 1e-15 m2 can appear in turned plates, as before.
Cost: one sort per opening and usually a few visibility tests against all edges; an exact sum only for nearly straight triples.
