"""🧭 Shared geometry of the tree lane: bone rest frames, quaternions and the world placement of body solids."""
import json
import math

CATALOG = "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/🌳️vegetation"


def load(slug):
    """📖 The asset text and its parsed asset."""
    text = open(f"{CATALOG}/{slug}/🔣️.json", encoding="utf-8").read()
    return text, json.loads(text)["asset"]


def rest_frames(asset):
    """🦴 Rest frame (origin, u, v, w as tuples) of every bone: a planar chain about world z with lateral offsets."""
    frames = {}
    for bone in asset["rig"]["bones"]:
        parent = frames.get(bone["parent"])
        if parent is None:
            o, angle = (bone["x"], bone["y"], bone.get("z", 0)), bone["angleDeg"]
        else:
            po, pa = parent["o"], parent["angle"]
            c, s = math.cos(math.radians(pa)), math.sin(math.radians(pa))
            o = (po[0] + c * bone["x"] - s * bone["y"], po[1] + s * bone["x"] + c * bone["y"], po[2] + bone.get("z", 0))
            angle = pa + bone["angleDeg"]
        c, s = math.cos(math.radians(angle)), math.sin(math.radians(angle))
        frames[bone["id"]] = {"o": o, "angle": angle, "u": (c, s, 0), "v": (-s, c, 0), "w": (0, 0, 1)}
    return frames


def to_world(frame, p):
    """🌍 A bone-local point in the world."""
    return tuple(frame["o"][k] + p[0] * frame["u"][k] + p[1] * frame["v"][k] + p[2] * frame["w"][k] for k in range(3))


def to_local(frame, p):
    """🏠 A world point in the frame of a bone."""
    d = [p[k] - frame["o"][k] for k in range(3)]
    return tuple(sum(d[k] * frame[a][k] for k in range(3)) for a in "uvw")


def direction_local(frame, d):
    """🧭 A world direction in the frame of a bone."""
    return tuple(sum(d[k] * frame[a][k] for k in range(3)) for a in "uvw")


def quat_matrix(q):
    """🔄 Rotation matrix (rows) of a unit quaternion [x, y, z, w]."""
    x, y, z, w = q
    return [[1 - 2 * (y * y + z * z), 2 * (x * y - z * w), 2 * (x * z + y * w)], [2 * (x * y + z * w), 1 - 2 * (x * x + z * z), 2 * (y * z - x * w)], [2 * (x * z - y * w), 2 * (y * z + x * w), 1 - 2 * (x * x + y * y)]]


def quat_multiply(a, b):
    """✖️ Hamilton product a b of quaternions [x, y, z, w]: b is applied first."""
    ax, ay, az, aw = a
    bx, by, bz, bw = b
    return [aw * bx + ax * bw + ay * bz - az * by, aw * by - ax * bz + ay * bw + az * bx, aw * bz + ax * by - ay * bx + az * bw, aw * bw - ax * bx - ay * by - az * bz]


def ellipsoid_world(frame, solid):
    """🥚 World centre and the three world semi-axis vectors of an ellipsoid solid."""
    t = solid.get("transform", {})
    m = quat_matrix(t.get("rotation", [0, 0, 0, 1]))
    centre = to_world(frame, t.get("translation", [0, 0, 0]))
    axes = []
    for j in range(3):
        local = [m[i][j] * solid["radii"][j] for i in range(3)]
        axes.append(tuple(local[0] * frame["u"][k] + local[1] * frame["v"][k] + local[2] * frame["w"][k] for k in range(3)))
    return centre, axes


def box(frame, solid):
    """📦 World box (min, max) of an ellipsoid or capsule solid."""
    if solid["kind"] == "ellipsoid":
        c, axes = ellipsoid_world(frame, solid)
        h = [math.sqrt(sum(a[k] ** 2 for a in axes)) for k in range(3)]
        return [c[k] - h[k] for k in range(3)], [c[k] + h[k] for k in range(3)]
    a, b = to_world(frame, solid["p0"]), to_world(frame, solid["p1"])
    return [min(a[k] - solid["r0"], b[k] - solid["r1"]) for k in range(3)], [max(a[k] + solid["r0"], b[k] + solid["r1"]) for k in range(3)]
