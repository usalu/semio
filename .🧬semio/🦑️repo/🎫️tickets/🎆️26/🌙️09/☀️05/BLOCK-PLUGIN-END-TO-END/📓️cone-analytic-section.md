# Certified cone plane section

`drawing/✂️section/🔺️cone/🟦️.ts` exports `sectionCone(view, projection, body, cone, matrix)`. It intersects the section plane with the certified finite cone using homogeneous rational conic arcs and the shared projection-aware subdivision helper, splits at the finite base and connects resulting base chords. A plane through the apex yields the analytic triangular section; outside, singular transforms, unsafe projection and excessive sampling refuse. The shared cap builder provides sliced progress and triangles. Registration belongs to the drawing owner and was not changed here.

Focused source tests passed 3/3 with 1,526 assertions in `20261230T081157686Z-74194-s12htu`, covering planar membership and finite-cone limits, horizontal/oblique cuts, base clipping, apex, outside, and perspective with nonuniform affine placement. Scoped TypeScript passed `20261230T081104409Z-50959-t2ulvj`. The full mounted clean-drawing production route remains to be run once registration lands; this direct verification is not a substitute.

The drawing owner registered the route and reported the actual clean-drawing cone test passing `20261230T081058563Z-47830-qygkzu`.
