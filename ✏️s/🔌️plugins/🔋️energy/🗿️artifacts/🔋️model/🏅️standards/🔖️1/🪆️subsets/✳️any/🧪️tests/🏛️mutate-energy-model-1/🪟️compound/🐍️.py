"""🪟️ Independent compound host and aperture semantics for the neutral mutation laws."""

import copy
import math

VECTOR_ROOTS = {
    "replace-surface-with-apertures-moves-host-and-windows": "shared://🧬️mutations/🧱️surface/🪟️compound-vertices/✅️moves",
    "replace-surface-with-apertures-refuses-missing-host": "shared://🧬️mutations/🧱️surface/🪟️compound-vertices/⛔️missing",
}
KIND = "replace-surface-with-apertures"
TOLERANCE = 1e-3


def _plane(points):
    if len(points) < 3 or any(len(point) != 3 or not all(math.isfinite(v) for v in point) for point in points):
        return None
    normal = [0.0, 0.0, 0.0]
    for a, b in zip(points, points[1:] + points[:1]):
        normal[0] += (a[1] - b[1]) * (a[2] + b[2])
        normal[1] += (a[2] - b[2]) * (a[0] + b[0])
        normal[2] += (a[0] - b[0]) * (a[1] + b[1])
    length = math.sqrt(sum(value * value for value in normal))
    if not math.isfinite(length) or length == 0:
        return None
    normal = [value / length for value in normal]
    if sum(abs(value) for value in normal) < 1e-12:
        return None
    anchor = points[0]
    area = 0.0
    for i in range(1, len(points) - 1):
        a = [points[i][axis] - anchor[axis] for axis in range(3)]
        b = [points[i + 1][axis] - anchor[axis] for axis in range(3)]
        cross = [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
        area += math.sqrt(sum(value * value for value in cross)) * 0.5
    if not math.isfinite(area) or area <= 0:
        return None
    if any(abs(sum((point[i] - anchor[i]) * normal[i] for i in range(3))) > TOLERANCE for point in points):
        return None
    return anchor, normal


def _fits(points, plane):
    if points and len(points) < 3:
        return False
    anchor, normal = plane
    return all(len(point) == 3 and all(math.isfinite(v) for v in point) and abs(sum((point[i] - anchor[i]) * normal[i] for i in range(3))) <= TOLERANCE for point in points)


def _rejected(before, code, target):
    return copy.deepcopy(before), {"status": "rejected", "code": code, "path": [str(target)]}


def forward(before, payload):
    """🔺️ Validate both complete hosted groups before replacing any authored ring."""
    model = before["model"]
    hosts = [row for row in model["surfaces"] if row["id"] == payload["id"]]
    if not hosts:
        return _rejected(before, "mutation.target-missing", payload["id"])
    if len(hosts) != 1:
        return _rejected(before, "mutation.target-mismatch", payload["id"])
    host = hosts[0]
    old_plane = _plane(host["vertices_m"])
    new_plane = _plane(payload["newVerticesM"])
    if old_plane is None or new_plane is None:
        return _rejected(before, "mutation.invariant", payload["id"])
    selected = {}
    for item in payload["apertures"]:
        ident = item["id"]
        if ident in selected:
            return _rejected(before, "mutation.target-mismatch", ident)
        selected[ident] = item["newVerticesM"]
        matches = [row for row in model["fenestrations"] if row["id"] == ident]
        if not matches:
            return _rejected(before, "mutation.target-missing", ident)
        if matches[0]["surface_id"] != payload["id"]:
            return _rejected(before, "mutation.target-mismatch", ident)
    for row in model["fenestrations"]:
        if row["surface_id"] != payload["id"]:
            continue
        ident = row["id"]
        if sum(other["id"] == ident for other in model["fenestrations"]) != 1:
            return _rejected(before, "mutation.target-mismatch", ident)
        if not _fits(row["vertices_m"], old_plane):
            return _rejected(before, "mutation.invariant", ident)
        ring = selected.get(ident, row["vertices_m"])
        if ring and len(ring) < 3:
            return _rejected(before, "mutation.invariant", ident)
        if not _fits(ring, new_plane):
            return _rejected(before, "mutation.target-mismatch", ident)
    result = copy.deepcopy(before)
    next_host = next(row for row in result["model"]["surfaces"] if row["id"] == payload["id"])
    next_host["vertices_m"] = copy.deepcopy(payload["newVerticesM"])
    for row in result["model"]["fenestrations"]:
        if row["id"] in selected:
            row["vertices_m"] = copy.deepcopy(selected[row["id"]])
    if result == before:
        return result, {"status": "no-op", "messages": [{"level": "warning", "code": "mutation.no-op"}]}
    return result, {"status": "applied", "messages": []}


def inverse(before, payload):
    """↩️ Preserve the historical host and selected rows in original rank order."""
    after, outcome = forward(before, payload)
    if outcome["status"] == "rejected" or after == before:
        return []
    selected = {row["id"] for row in payload["apertures"]}
    host = next(row for row in before["model"]["surfaces"] if row["id"] == payload["id"])
    rows = [{"id": row["id"], "newVerticesM": copy.deepcopy(row["vertices_m"])} for row in before["model"]["fenestrations"] if row["id"] in selected]
    return [(KIND, {"id": payload["id"], "newVerticesM": copy.deepcopy(host["vertices_m"]), "apertures": rows})]


VOCABULARY = {KIND: forward}
EXTRA_INVERT = {KIND: inverse}
