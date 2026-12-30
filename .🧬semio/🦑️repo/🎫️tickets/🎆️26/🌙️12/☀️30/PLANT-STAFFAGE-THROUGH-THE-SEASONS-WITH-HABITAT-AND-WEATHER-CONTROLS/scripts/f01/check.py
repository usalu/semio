"""🧪️ Third-party check of the f01 helpers with numpy: `python check.py <vectors.json>` (from `node vectors.ts`).

- `hullSites`: every place lies `sinkM` inside the mesh of its mass along its direction (numpy ray casting over all triangles) and in no other mass ellipsoid.
- `carriers`: every twig starts on a limb axis within its radius, ends inside its mass, and tapers.
- `zoned`: the zones are disjoint, cover every mass of the material once, and hold their shares.
"""
import json
import sys

import numpy as np

data = json.load(open(sys.argv[1]))
masses = {m["id"]: m for m in data["masses"]}
failures = []


def depth(mass, p):
    """📏️ 0 at the centre of a mass ellipsoid, 1 on its surface."""
    v = np.asarray(p) - np.asarray(mass["centre"])
    return float(np.linalg.norm([np.dot(v, a) / r for a, r in zip(mass["axes"], mass["radii"])]))


def exit_of(mesh, origin, d):
    """🎯️ The farthest crossing of a ray with a mesh (Möller and Trumbore, vectorised)."""
    v = np.asarray(mesh["vertices"])
    t = np.asarray(mesh["triangles"])
    a, e1, e2 = v[t[:, 0]], v[t[:, 1]] - v[t[:, 0]], v[t[:, 2]] - v[t[:, 0]]
    h = np.cross(d, e2)
    det = np.einsum("ij,ij->i", e1, h)
    ok = np.abs(det) > 1e-12
    s = origin - a
    u = np.einsum("ij,ij->i", s, h) / np.where(ok, det, 1)
    q = np.cross(s, e1)
    w = np.einsum("j,ij->i", d, q) / np.where(ok, det, 1)
    far = np.einsum("ij,ij->i", e2, q) / np.where(ok, det, 1)
    hit = ok & (u >= -1e-9) & (w >= -1e-9) & (u + w <= 1 + 1e-9) & (far > 0)
    return float(far[hit].max()) if hit.any() else None


worst = 0.0
for site in data["sites"]:
    mass, mesh = masses[site["mass"]], data["meshes"].get(site["mass"])
    p, d = np.asarray(site["p"]), np.asarray(site["d"])
    if mesh is not None:
        surface = exit_of(mesh, np.asarray(mass["centre"]), d)
        along = float(np.dot(p - np.asarray(mass["centre"]), d))
        if surface is None or abs(surface - along - data["sinkM"]) > 2e-4:
            failures.append(f"site on {site['mass']}: {along:.4f} m from the centre, surface at {surface}")
        else:
            worst = max(worst, abs(surface - along - data["sinkM"]))
    outside = p + d * (data["sinkM"] + 0.02)
    inside = [m["id"] for m in data["masses"] if m["id"] != site["mass"] and depth(m, outside) < 0.98]
    if inside:
        failures.append(f"site on {site['mass']} is covered by {inside[:3]}")
print(f"{'ok  ' if not failures else 'FAIL'} hullSites: {len(data['sites'])} places, worst deviation from the sunk surface {worst:.2e} m (limit 2e-04)")

before = len(failures)
segments = [(np.asarray(axis["path"][i]), np.asarray(axis["path"][i + 1]), max(axis["radii"][i], axis["radii"][i + 1])) for axis in data["axes"] for i in range(len(axis["path"]) - 1)]
for twig in data["carriers"]:
    start, end = np.asarray(twig["path"][0]), np.asarray(twig["path"][-1])
    gap = min(float(np.linalg.norm(start - (a + (b - a) * np.clip(np.dot(start - a, b - a) / max(np.dot(b - a, b - a), 1e-12), 0, 1)))) - r for a, b, r in segments)
    if gap > 1e-3:
        failures.append(f"carrier of {twig['mass']} starts {gap:.3f} m off the wood")
    if depth(masses[twig["mass"]], end) > 0.45:
        failures.append(f"carrier of {twig['mass']} ends at depth {depth(masses[twig['mass']], end):.2f}")
    if any(b > a + 1e-9 for a, b in zip(twig["radii"], twig["radii"][1:])):
        failures.append(f"carrier of {twig['mass']} does not taper")
print(f"{'ok  ' if len(failures) == before else 'FAIL'} carriers: {len(data['carriers'])} twigs start on the wood, end inside their mass and taper")

before = len(failures)
named = [entry[:-1] for zone in data["zones"] for entry in zone["ids"]]
sun = {m["id"] for m in data["masses"] if m["material"] == "chestnut-leaf-sun"}
if len(named) != len(set(named)):
    failures.append("zones overlap")
if not sun <= set(named):
    failures.append(f"{len(sun - set(named))} masses are in no zone")
share = len([entry for entry in data["zones"][0]["ids"] if entry[:-1] in sun]) / max(1, len(sun))
if abs(share - 0.3) > 0.03:
    failures.append(f"first zone holds {share:.2f} instead of 0.30")
print(f"{'ok  ' if len(failures) == before else 'FAIL'} zoned: {len(sun)} masses in {len(data['zones'])} disjoint zones, first share {share:.2f}")
for failure in failures[:12]:
    print("  ", failure)
sys.exit(1 if failures else 0)
