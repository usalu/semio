"""🔮️ Independent oracle of the cell-selection fixtures: layer and neighbour expansion, cell-code packing and one-step candidates."""
import json
import pathlib
import sys

FIXTURE = json.loads((pathlib.Path(__file__).parent.parent / "🧫️fixtures" / "🔣️.json").read_text(encoding="utf-8"))
AXES = {"x": 0, "y": 1, "z": 2}


def cells(size):
    return [(x, y, z) for z in range(size[2]) for y in range(size[1]) for x in range(size[0])]


def expand(row, grid):
    size = (grid["width"], grid["height"], grid["depth"])
    inside = set(cells(size))
    anchors = {tuple(int(part) for part in name.split(":")) for name in row["anchors"] if name.count(":") == 2 and not name.startswith("tile")} & inside
    visible = {cell for cell in inside if all(layer == 0 or layer - 1 == at for layer, at in zip(row["shown"], cell))}
    axis = AXES[row["axis"]]
    if row["kind"] == "layer":
        wanted = {cell for cell in inside if cell[axis] in {anchor[axis] for anchor in anchors}}
    elif row["kind"] == "column":
        wanted = {cell for cell in inside if any(all(cell[i] == anchor[i] for i in range(3) if i != axis) for anchor in anchors)}
    elif row["kind"] == "neighbours":
        wanted = set(anchors)
        for anchor in anchors:
            for dimension in range(3):
                for step in (1, -1):
                    moved = list(anchor)
                    moved[dimension] += step
                    if grid["periodic"][dimension]:
                        moved[dimension] %= size[dimension]
                    wanted |= {tuple(moved)} & inside
        wanted = anchors | (wanted & visible)
        return wanted
    else:
        wanted = anchors
    return wanted & visible


def pack(codes, width):
    total = sum(code << (index * width) for index, code in enumerate(codes))
    symbols = (len(codes) * width + 5) // 6
    alphabet = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/"
    return "".join(alphabet[(total >> (6 * index)) & 63] for index in range(symbols))


def candidates(case, tiles, rules):
    allowed = {}
    for a, b, verdict in rules:
        allowed[(a, b)] = verdict
    pinned = {int(key): value for key, value in case["pinned"].items()}
    restricted = {int(key): value for key, value in case["restricted"].items()}

    def domain(x):
        if x in case["masked"]:
            return []
        if x in pinned:
            return [pinned[x]]
        return [tile for tile in tiles if tile in restricted.get(x, tiles)]

    result = []
    for x in range(3):
        left = domain(x)
        if x + 1 < 3 and x + 1 not in case["masked"]:
            left = [t for t in left if any(allowed.get((t, u), False) for u in domain(x + 1))]
        if x - 1 >= 0 and x - 1 not in case["masked"]:
            left = [t for t in left if any(allowed.get((u, t), False) for u in domain(x - 1))]
        result.append(left)
    return result


def step(row, grid):
    size = (grid["width"], grid["height"], grid["depth"])
    visible = [cell for cell in cells(size) if all(layer == 0 or layer - 1 == at for layer, at in zip(row["shown"], cell))]
    chosen = [cell for name in row["selected"] for cell in visible if ":".join(map(str, cell)) == name]
    if not chosen:
        target = visible[0]
    else:
        target = list(chosen[-1])
        axis, delta = row["direction"] // 2, -1 if row["direction"] % 2 else 1
        target[axis] += delta
        if grid["periodic"][axis]:
            target[axis] %= size[axis]
        target = tuple(target) if tuple(target) in visible else chosen[-1]
    kept = [cell for cell in chosen if cell != target] if row["extend"] else []
    return [":".join(map(str, cell)) for cell in kept + [target]]


def main():
    failures = []
    for row in FIXTURE["layers"]:
        got = [":".join(map(str, cell)) for cell in sorted(expand(row, FIXTURE["grid"]), key=lambda c: c[::-1])]
        if got != row["expect"]:
            failures.append(f"layers {row['name']}: {got}")
    for row in FIXTURE["steps"]:
        got = step(row, FIXTURE["grid"])
        if got != row["expect"]:
            failures.append(f"steps {row['name']}: {got}")
    for row in FIXTURE["codes"]:
        if pack(row["codes"], row["width"]) != row["text"] or row["width"] != max(1, (2 * row["tiles"]).bit_length()):
            failures.append(f"codes {row['name']}: {pack(row['codes'], row['width'])}")
    suite = FIXTURE["candidates"]
    for case in suite["cases"]:
        got = candidates(case, suite["tiles"], suite["rules"])
        if got != case["expect"]:
            failures.append(f"candidates {case['name']}: {got}")
    for failure in failures:
        print(failure)
    print(f"checked {len(FIXTURE['layers'])} layer, {len(FIXTURE['codes'])} code, {len(FIXTURE['steps'])} step and {len(suite['cases'])} candidate vector(s): {len(failures)} failure(s)")
    return 1 if failures else 0


if __name__ == "__main__":
    sys.exit(main())
