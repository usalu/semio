"""🔮️ Independent oracle for the tree evaluation cases: evaluates every `scene + cursor` with a third-party mesh boolean library
(manifold3d, falling back to trimesh) instead of our B-Rep kernel, following the design rules of the derivation tree, and compares
piece counts, states and volumes with the case's expected tree.

Run: uv run --with manifold3d --with numpy python tree-oracle.py [cases dir]"""
import json, math, pathlib, sys

import numpy as np

SEGMENTS = 2048
VOLUME_TOLERANCE = 2e-4
ORDER_TOLERANCE = 1e-7


class ManifoldBackend:
    name = "manifold3d"

    def __init__(self):
        import manifold3d
        self.lib = manifold3d.Manifold

    def primitive(self, spec):
        kind = spec["kind"]
        if kind == "box":
            return self.lib.cube([spec["width"], spec["depth"], spec["height"]], True)
        if kind == "cylinder":
            return self.lib.cylinder(spec["height"], spec["radius"], spec["radius"], SEGMENTS, True)
        if kind == "sphere":
            return self.lib.sphere(spec["radius"], SEGMENTS)
        raise ValueError(f"unsupported solid kind {kind}")

    def transform(self, solid, matrix):
        return solid.transform(matrix[:3, :])

    def difference(self, a, b):
        return a - b

    def union(self, a, b):
        return a + b

    def empty(self, solid):
        return solid.is_empty() or solid.volume() < 1e-12

    def volume(self, solid):
        return solid.volume()

    def parts(self, solid):
        return solid.decompose()

    def centroid(self, solid):
        mesh = solid.to_mesh()
        points = np.asarray(mesh.vert_properties)[:, :3].astype(float)
        triangles = np.asarray(mesh.tri_verts).astype(int)
        return centroid_of(points, triangles)

    def bounds(self, solid):
        box = solid.bounding_box()
        return list(box[:3]), list(box[3:])


class TrimeshBackend:
    name = "trimesh"

    def __init__(self):
        import trimesh
        self.trimesh = trimesh

    def primitive(self, spec):
        kind = spec["kind"]
        if kind == "box":
            return self.trimesh.creation.box(extents=[spec["width"], spec["depth"], spec["height"]])
        if kind == "cylinder":
            return self.trimesh.creation.cylinder(radius=spec["radius"], height=spec["height"], sections=SEGMENTS)
        if kind == "sphere":
            return self.trimesh.creation.icosphere(subdivisions=5, radius=spec["radius"])
        raise ValueError(f"unsupported solid kind {kind}")

    def transform(self, solid, matrix):
        moved = solid.copy()
        moved.apply_transform(matrix)
        return moved

    def difference(self, a, b):
        try:
            return self.trimesh.boolean.difference([a, b])
        except ValueError:
            return self.trimesh.Trimesh()

    def union(self, a, b):
        return self.trimesh.boolean.union([a, b])

    def empty(self, solid):
        return len(solid.faces) == 0 or abs(solid.volume) < 1e-12

    def volume(self, solid):
        return abs(solid.volume)

    def parts(self, solid):
        return solid.split(only_watertight=False)

    def centroid(self, solid):
        return centroid_of(np.asarray(solid.vertices), np.asarray(solid.faces))

    def bounds(self, solid):
        low, high = solid.bounds
        return list(low), list(high)


def centroid_of(points, triangles):
    a, b, c = (points[triangles[:, index]] for index in range(3))
    signed = np.einsum("ij,ij->i", a, np.cross(b, c)) / 6.0
    total = signed.sum()
    if abs(total) < 1e-300:
        return points.mean(axis=0)
    return ((a + b + c) / 4.0 * signed[:, None]).sum(axis=0) / total


def backend():
    try:
        return ManifoldBackend()
    except ImportError:
        return TrimeshBackend()


def pose_matrix(pose):
    axis = np.asarray(pose["axis"], dtype=float)
    length = np.linalg.norm(axis)
    matrix = np.eye(4)
    if pose["angle"] != 0.0 and length > 0:
        x, y, z = axis / length
        sine, cosine = math.sin(pose["angle"]), math.cos(pose["angle"])
        skew = np.array([[0, -z, y], [z, 0, -x], [-y, x, 0]])
        matrix[:3, :3] = cosine * np.eye(3) + sine * skew + (1 - cosine) * np.outer([x, y, z], [x, y, z])
    matrix[:3, 3] = pose["position"]
    return matrix


def solid_of(lib, spec, pose):
    return lib.transform(lib.primitive(spec), pose_matrix(pose))


def tool_of(lib, measure):
    if measure["measure"] == "drill":
        return solid_of(lib, {"kind": "cylinder", "radius": measure["radius"], "height": measure["depth"]}, measure["pose"])
    return solid_of(lib, measure.get("tool") or measure["component"], measure["pose"])


def ordered_lumps(lib, solid):
    lumps = [part for part in lib.parts(solid) if not lib.empty(part)]
    keyed = [(lib.centroid(part), lib.volume(part), part) for part in lumps]

    def compare(left, right):
        for axis in range(3):
            if abs(left[0][axis] - right[0][axis]) > ORDER_TOLERANCE:
                return -1 if left[0][axis] < right[0][axis] else 1
        return -1 if left[1] < right[1] else (1 if left[1] > right[1] else 0)
    import functools
    return [part for _, _, part in sorted(keyed, key=functools.cmp_to_key(compare))]


def evaluate(lib, scene, cursor):
    """Returns {pieces: id -> {state, volume}, steps: id -> {state, outputs, attachment}, leaves, detached: [(id, state)]}."""
    steps = scene["steps"]
    limit = len(steps) if cursor is None else min(cursor, len(steps))
    stock = scene["stock"]
    slots = {stock["id"]: {"solid": solid_of(lib, stock["solid"], stock["pose"]), "consumer": None}}
    slots[stock["id"]]["volume"] = lib.volume(slots[stock["id"]]["solid"])
    pieces, step_info, detached, order = {}, {}, [], [stock["id"]]
    referenced = {}
    for step in steps:
        producer, _, output = step["input"].rpartition("#")
        if producer and output.isdigit():
            referenced[producer] = max(referenced.get(producer, 0), int(output))
    for index, step in enumerate(steps):
        slot = slots.get(step["input"])
        if slot is None or slot["consumer"] is not None:
            detached.append((step["id"], "missingInput"))
            continue
        slot["consumer"] = (index, step["id"])
        if index >= limit:
            info = {"state": "pending", "outputs": [], "attachment": None}
            for output in range(referenced.get(step["id"], 0) + 1):
                identity = f"{step['id']}#{output}"
                slots[identity] = {"solid": None, "consumer": None, "volume": 0.0, "placeholder": True}
                info["outputs"].append(identity)
                order.append(identity)
            step_info[step["id"]] = info
            continue
        info = {"state": "evaluated", "outputs": [], "attachment": None}
        measure = step["measure"]
        if not step.get("enabled", True):
            info["state"] = "disabled"
            outputs = [slot["solid"]]
        else:
            tool = tool_of(lib, measure)
            if measure["measure"] == "attach":
                outputs = [lib.union(slot["solid"], tool)]
                info["attachment"] = {"id": f"{step['id']}@component", "volume": lib.volume(tool)}
            else:
                remainder = lib.difference(slot["solid"], tool)
                outputs = [] if lib.empty(remainder) else ordered_lumps(lib, remainder)
        for output, solid in enumerate(outputs):
            identity = f"{step['id']}#{output}"
            slots[identity] = {"solid": solid, "consumer": None, "volume": lib.volume(solid)}
            info["outputs"].append(identity)
            order.append(identity)
        step_info[step["id"]] = info
    for identity in order:
        slot = slots[identity]
        consumed = slot["consumer"] is not None and slot["consumer"][0] < limit
        state = "pending" if slot.get("placeholder") else ("consumed" if consumed else "leaf")
        pieces[identity] = {"state": state, "volume": slot["volume"]}
    leaves = [identity for identity in tree_order(slots, step_info, scene) if pieces[identity]["state"] == "leaf"]
    return {"pieces": pieces, "steps": step_info, "leaves": leaves, "detached": detached}


def tree_order(slots, step_info, scene):
    result = []

    def piece(identity):
        result.append(identity)
        consumer = slots[identity]["consumer"]
        if consumer is not None:
            for output in step_info[consumer[1]]["outputs"]:
                piece(output)
    piece(scene["stock"]["id"])
    return result


def flatten(expected):
    pieces, steps = {}, {}

    def piece(node):
        pieces[node["id"]] = node
        if node.get("step"):
            step(node["step"])

    def step(node):
        steps[node["id"]] = node
        for output in node["outputs"]:
            piece(output)
    piece(expected["root"])
    return pieces, steps


def compare(case, lib):
    problems = []
    got = evaluate(lib, case["scene"], case["cursor"])
    expected = case["expected"]
    pieces, steps = flatten(expected)
    if got["leaves"] != expected["leaves"]:
        problems.append(f"leaves {got['leaves']} != {expected['leaves']}")
    if got["detached"] != [(node["id"], node["state"]) for node in expected["detached"]]:
        problems.append(f"detached {got['detached']} != {[(n['id'], n['state']) for n in expected['detached']]}")
    if set(got["pieces"]) != set(pieces):
        problems.append(f"piece ids {sorted(got['pieces'])} != {sorted(pieces)}")
    for identity, piece in pieces.items():
        actual = got["pieces"].get(identity)
        if actual is None:
            continue
        if actual["state"] != piece["state"]:
            problems.append(f"{identity} state {actual['state']} != {piece['state']}")
        if abs(actual["volume"] - piece["volume"]) > VOLUME_TOLERANCE:
            problems.append(f"{identity} volume {actual['volume']:.6f} != {piece['volume']:.6f}")
    for identity, step in steps.items():
        actual = got["steps"].get(identity)
        if actual is None:
            problems.append(f"step {identity} missing")
            continue
        if actual["state"] != step["state"]:
            problems.append(f"{identity} step state {actual['state']} != {step['state']}")
        if len(actual["outputs"]) != len(step["outputs"]):
            problems.append(f"{identity} outputs {len(actual['outputs'])} != {len(step['outputs'])}")
        if (actual["attachment"] is None) != (step.get("attachment") is None):
            problems.append(f"{identity} attachment presence differs")
        elif actual["attachment"] and abs(actual["attachment"]["volume"] - step["attachment"]["volume"]) > VOLUME_TOLERANCE:
            problems.append(f"{identity} attachment volume {actual['attachment']['volume']:.6f} != {step['attachment']['volume']:.6f}")
    return problems, got


def main():
    directory = pathlib.Path(sys.argv[1]) if len(sys.argv) > 1 else None
    if directory is None:
        root = pathlib.Path(__file__).resolve()
        while not (root / "CLAUDE.md").exists():
            root = root.parent
        directory = next(root.glob("✏️s/*/*/*/*/*/*/*/*/🧬️schema/💡️inferences/🌳tree/🧪️tests/🧫️cases"))
    lib = backend()
    failures = 0
    files = sorted(directory.glob("*.json"))
    print(f"backend {lib.name}, {len(files)} cases in {directory}")
    for file in files:
        case = json.loads(file.read_text(encoding="utf-8"))
        problems, got = compare(case, lib)
        counts = {identity: len(info["outputs"]) for identity, info in got["steps"].items()}
        print(("PASS " if not problems else "FAIL ") + case["name"] + f"  leaves={len(got['leaves'])} outputs={counts}")
        for problem in problems:
            print("     ", problem)
        failures += bool(problems)
    print(f"{len(files) - failures}/{len(files)} cases agree with {lib.name}")
    sys.exit(1 if failures else 0)


if __name__ == "__main__":
    main()
