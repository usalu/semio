# /// script
# requires-python = ">=3.10"
# dependencies = ["numpy", "scipy", "trimesh", "python-fcl"]
# ///
"""🔮️ Third-party judge of 3D nesting layouts: python-fcl and trimesh check overlap, clearance,
containment, obstacles and fill of every `*.json` file of a directory.

Run with `uv run 🐍️.py <directory>`; exits 1 on a violation and 2 when there is nothing to judge.
"""

import json
import sys
from pathlib import Path

import fcl
import numpy as np
import trimesh

TOUCH = 1e-4
SLACK = 1e-3


def rotation_matrix(q):
    """🌀️ Rotation matrix of a quaternion `[w, x, y, z]`."""
    return trimesh.transformations.quaternion_matrix(q)[:3, :3]


class Solid:
    """🧊️ A placed box or closed mesh with a full and a slightly shrunk collision object."""

    def __init__(self, shape, position, rotation):
        r, t = rotation_matrix(rotation), np.asarray(position, float)
        if "box" in shape:
            size = np.asarray(shape["box"]["size"], float)
            mesh = trimesh.creation.box(extents=size)
            full, core = fcl.Box(*size), fcl.Box(*np.maximum(size - 2 * TOUCH, TOUCH))
        else:
            mesh = closed_mesh(shape["mesh"])
            full = bvh(mesh.vertices, mesh.faces)
            core = bvh(mesh.vertices - TOUCH * mesh.vertex_normals, mesh.faces)
        placed = fcl.Transform(r, t)
        self.full = fcl.CollisionObject(full, placed)
        self.core = fcl.CollisionObject(core, placed)
        self.vertices = mesh.vertices @ r.T + t
        self.triangles = self.vertices[mesh.faces]
        self.volume = abs(float(mesh.volume))
        self.low, self.high = self.vertices.min(axis=0), self.vertices.max(axis=0)

    def contains(self, point):
        """🎯️ Winding number test of a point against the closed surface."""
        a, b, c = (self.triangles[:, k] - point for k in range(3))
        la, lb, lc = (np.linalg.norm(v, axis=1) for v in (a, b, c))
        num = np.einsum("ij,ij->i", a, np.cross(b, c))
        den = la * lb * lc + np.einsum("ij,ij->i", a, b) * lc + np.einsum("ij,ij->i", b, c) * la + np.einsum("ij,ij->i", c, a) * lb
        return abs(np.arctan2(num, den).sum() / (2 * np.pi)) > 0.5

    def core_point(self):
        """📍️ A point just inside the surface, used to detect full nesting."""
        a, b, c = self.triangles[0]
        normal = np.cross(b - a, c - a)
        return (a + b + c) / 3 - TOUCH * normal / np.linalg.norm(normal)


def closed_mesh(data):
    """🔺️ Welded trimesh of an indexed triangle list, refused when open."""
    mesh = trimesh.Trimesh(vertices=data["vertices"], faces=data["triangles"], process=True)
    if not mesh.is_watertight:
        raise ValueError("mesh is not watertight")
    trimesh.repair.fix_normals(mesh)
    return mesh


def bvh(vertices, faces):
    """🌳️ fcl triangle hierarchy."""
    model = fcl.BVHModel()
    model.beginModel(len(vertices), len(faces))
    model.addSubModel(np.ascontiguousarray(vertices, float), np.ascontiguousarray(faces, np.int64))
    model.endModel()
    return model


def clash(a, b, clearance):
    """💥️ `overlap`, `clearance` or None for two placed solids."""
    reach = clearance + SLACK
    if np.any(a.low > b.high + reach) or np.any(b.low > a.high + reach):
        return None
    if fcl.collide(a.core, b.core, fcl.CollisionRequest(), fcl.CollisionResult()) or a.contains(b.core_point()) or b.contains(a.core_point()):
        return "overlap"
    if clearance > SLACK and fcl.distance(a.full, b.full, fcl.DistanceRequest(), fcl.DistanceResult()) < clearance - SLACK:
        return "clearance"
    return None


def contained(part, container, wall):
    """🫙️ Whether a placed part lies inside a container, `wall` away from its surface."""
    shape, v = container["shape"], part.vertices
    if "box" in shape:
        size = np.asarray(shape["box"]["size"], float)
        return bool(np.all(v >= wall - SLACK) and np.all(v <= size - wall + SLACK))
    if "cylinder" in shape:
        radius, height = shape["cylinder"]["radius"], shape["cylinder"]["height"]
        radial = np.hypot(v[:, 0] - radius, v[:, 1] - radius)
        return bool(np.all(radial <= radius - wall + SLACK) and np.all(v[:, 2] >= wall - SLACK) and np.all(v[:, 2] <= height - wall + SLACK))
    hull = Solid(shape, [0, 0, 0], [1, 0, 0, 0])
    if fcl.collide(part.core, hull.full, fcl.CollisionRequest(), fcl.CollisionResult()) or not hull.contains(part.core_point()):
        return False
    return wall <= SLACK or fcl.distance(part.full, hull.full, fcl.DistanceRequest(), fcl.DistanceResult()) >= wall - SLACK


def container_volume(shape):
    """📦️ Volume of a container."""
    if "box" in shape:
        return float(np.prod(shape["box"]["size"]))
    if "cylinder" in shape:
        return float(np.pi * shape["cylinder"]["radius"] ** 2 * shape["cylinder"]["height"])
    return abs(float(closed_mesh(shape["mesh"]).volume))


def judge(case):
    """⚖️ Violations, placed count, fill ratio and height of one case."""
    problem, layout = case["problem"], case["layout"]
    parts, containers = problem["parts"], problem["containers"]
    base = problem.get("rules", {}).get("clearance", 0.0)
    faults, bins, seen, mass = [], {}, set(), {}
    for entry in layout:
        p, c, k, n = entry["part"], entry["copy"], entry["container"], entry["containerCopy"]
        name = f"part {p}#{c}"
        if not (0 <= p < len(parts) and 0 <= c < parts[p]["quantity"]):
            faults.append(f"{name}: unknown part copy")
            continue
        if not (0 <= k < len(containers) and 0 <= n < containers[k].get("quantity", 1)):
            faults.append(f"{name}: unknown container {k}#{n}")
            continue
        if (p, c) in seen:
            faults.append(f"{name}: placed twice")
            continue
        seen.add((p, c))
        part, container = parts[p], containers[k]
        if part.get("containers") and k not in part["containers"]:
            faults.append(f"{name}: container {k} not allowed")
        solid = Solid(part["shape"], entry["position"], entry["rotation"])
        own = max(base, part.get("clearance", 0.0))
        if not contained(solid, container, container.get("wallClearance", 0.0)):
            faults.append(f"{name}: outside container {k}#{n}")
        for i, obstacle in enumerate(container.get("obstacles", [])):
            fixed = Solid(obstacle["shape"], obstacle.get("position", [0, 0, 0]), obstacle.get("rotation", [1, 0, 0, 0]))
            kind = clash(solid, fixed, own)
            if kind:
                faults.append(f"{name}: {kind} with obstacle {i}")
        for other_name, other, other_own in bins.setdefault((k, n), []):
            kind = clash(solid, other, max(own, other_own))
            if kind:
                faults.append(f"{other_name} and {name}: {kind}")
        bins[(k, n)].append((name, solid, own))
        mass[(k, n)] = mass.get((k, n), 0.0) + part.get("mass", 1.0)
    for (k, n), total in mass.items():
        limit = containers[k].get("maxMass")
        if limit is not None and total > limit + SLACK:
            faults.append(f"container {k}#{n}: mass {total} above {limit}")
    room = sum(container_volume(containers[k]["shape"]) for k, _ in bins)
    volume = sum(s.volume for members in bins.values() for _, s, _ in members)
    fill = volume / room if room else 0.0
    if fill > 1.0 + 1e-6:
        faults.append(f"fill {fill:.4f} above 1")
    height = max((float(s.high[2]) for members in bins.values() for _, s, _ in members), default=0.0)
    wanted = sum(part["quantity"] for part in parts)
    return faults, f"placed {len(seen)}/{wanted}, containers {len(bins)}, fill {fill:.1%}, height {height:g}"


def main(argv):
    """🚪️ Judges every file of the directory given as the only argument."""
    sys.stdout.reconfigure(encoding="utf-8")
    files = sorted(Path(argv[1]).glob("*.json")) if len(argv) == 2 else []
    if not files:
        print("usage: oracle <directory with *.json cases>", file=sys.stderr)
        return 2
    failed = 0
    for path in files:
        try:
            faults, summary = judge(json.loads(path.read_text(encoding="utf-8")))
        except (ValueError, KeyError, IndexError, TypeError) as error:
            faults, summary = [f"unreadable case: {error!r}"], "not judged"
        failed += bool(faults)
        print(f"{'FAIL' if faults else 'ok'} {path.name}: {summary}")
        for fault in faults[:10]:
            print(f"  {fault}")
        if len(faults) > 10:
            print(f"  and {len(faults) - 10} more")
    print(f"{len(files) - failed}/{len(files)} cases valid")
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
