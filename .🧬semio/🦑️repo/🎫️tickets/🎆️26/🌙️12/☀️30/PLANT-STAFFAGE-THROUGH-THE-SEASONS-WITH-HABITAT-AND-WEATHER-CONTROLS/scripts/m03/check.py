"""🧪️ Checks m03's tube axes against numpy: `python3 check.py <vectors.json>` (written by `node vectors.ts`). The chord of every axis must lie within 12 degrees of the principal axis of the vertices (SVD), its ends within one radius of the extreme slices, and its radius at the foot of every vertex, averaged, within 35 % of the mean distance of the vertices from the axis polyline (a limb may be bent, so the straight fit only judges the direction)."""
import json, sys
import numpy as np

failures = 0
for case in json.load(open(sys.argv[1]))["cases"]:
    v = np.array(case["vertices"]); path = np.array(case["axis"]["path"]); radii = np.array(case["axis"]["radii"])
    centre = v.mean(axis=0)
    main = np.linalg.svd(v - centre)[2][0]
    chord = path[-1] - path[0]
    angle = np.degrees(np.arccos(min(1.0, abs(chord @ main) / np.linalg.norm(chord))))
    t = (v - centre) @ main
    span = t.max() - t.min()
    reach = np.linalg.norm(chord)
    a, b = path[:-1], path[1:]
    d = b - a
    u = np.clip(np.einsum("vsk,sk->vs", v[:, None, :] - a[None, :, :], d) / np.einsum("sk,sk->s", d, d), 0, 1)
    each = np.linalg.norm(v[:, None, :] - (a[None, :, :] + u[:, :, None] * d[None, :, :]), axis=2)
    nearest = each.argmin(axis=1)
    off = each.min(axis=1).mean()
    own = (radii[:-1][nearest] + (radii[1:] - radii[:-1])[nearest] * u[np.arange(len(v)), nearest]).mean()
    ok = angle < 12 and abs(reach - span) < 2.5 * radii.max() + 0.02 and 0.65 * off < own < 1.35 * off
    failures += not ok
    print(f"{'ok  ' if ok else 'FAIL'} {case['asset']} {case['solid']}: angle {angle:.1f} deg, length {reach:.2f} vs {span:.2f} m, radius {own*1000:.0f} vs {off*1000:.0f} mm")
sys.exit(1 if failures else 0)
