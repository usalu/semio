# 125: two edges of radius R, one of radius r < R

Derivation checked: holds when the face shared by the R edges is perpendicular to the other two (boxes, straight prisms). Spine `c(θ) = c0 − h(1−cos θ) + m a sin θ` (a = R−r, m the shared face's outward normal) runs from the r edge's centre line to rest on the shared face; the contact curves meet there. Built as a third corner kind (sphere, tangent joint, canal), not by staging: each R patch is trimmed by its contact curve.

R1 > R2 > r does **not** follow: the two offset cylinders reach the r edge's centre line at different heights (z = R1 and R2), so their intersection does not start there. It stays on 123's spline chain.

Spline with 384 sections, refused above 1e-7 from the envelope (then 123's smallest-radius notice). No notice otherwise. Changes 123's 3/1/3 law row.

Nothing compiled or run (rustfmt parses). Volume 450.19 from the Node dense mesh.

Reviewer, check: the pole at the apex in `validate_sync` and tessellation (u = 1 collapses, p-curve ring has a gap there); surface orientation swap; contact-curve p-curves on the R cylinders (FIT_EPS); `trims` in `trim_patch`; all 12 box edges with 3/1/3. Laws: engine `⚖️corner-canal`, `⚖️corner-radii`, flow `📣️retained-notices` (retained path for 3/1/3).
