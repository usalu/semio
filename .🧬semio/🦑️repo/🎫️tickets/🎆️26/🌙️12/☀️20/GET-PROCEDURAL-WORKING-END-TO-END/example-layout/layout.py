"""📐️ Lays out every bundled procedural example graph: layered left to right, crossing-reduced, overlap-free.

Usage: python3 layout.py [--write] TREE...   (the first tree supplies the operator manifests)
Only the numbers inside `layout={...}` change."""
import glob, json, os, random, re, stat, sys

ROOT = "✏️s/🔌️plugins/🌀️procedural/🗿️artifacts"
PATTERN = ROOT + "/*/🏅️standards/🔖️1/🪆️subsets/✳️any/📚️examples/*/🖼️assets/**/*.dsl.semio"
HGAP, VGAP, CHAR = 80, 36, 8.5
MAXW, MINW, PREVIEW = 220, 72, (220, 202)

def operators(tree):
    found = {}
    for path in glob.glob(tree + "/✏️s/🔌️plugins/🌊️flow/🧩️extensions/*/🧩️component/🔣️.json"):
        for topic in json.load(open(path))["manifest"]["topicContributions"]:
            text = topic.get("payload", {}).get("manifestJson")
            if text:
                for op in json.loads(text).get("contributes", {}).get("operators", []):
                    found[op["id"]] = op
    source = open(tree + "/✏️s/🔌️plugins/🌊️flow/🧩️extensions/🖍️draw/🦀️.rs", encoding="utf-8").read()
    for line in source.splitlines():
        row = re.search(r'row\(\w+, \["([\w.]+)", "([^"]+)", "[^"]+",', line)
        if row and row.group(1) not in found:
            ports, out = line.split("], made(")[0] if "], made(" in line else line, []
            names = []
            for call, name in re.findall(r'(number|drawing|word|color_value|flag|items|rgba|typed|corners)\((?:&?"(\w+)")?', ports):
                names += [name + part for part in "RGBA"] if call == "rgba" else [name or "points"]
            out = [{"name": "draw.drawing", "abbreviation": "Drw"}]
            if "], made(" not in line:
                results = re.findall(r'(?:list_result|result)\("(\w+)"', line)
                names = [n for n in names if n not in results]
                out = [{"name": n, "abbreviation": n} for n in results]
            found[row.group(1)] = {"name": row.group(2), "inputs": [{"name": n} for n in names], "outputs": out}
    found.setdefault("math.expression", {"name": "Expression", "inputs": [], "outputs": [{"name": "result", "abbreviation": "Res"}], "variadicInput": True})
    return found

def height(rows):
    return 40 + 18 * max(rows, 1)

def clamp(width):
    return int(min(MAXW, max(MINW, width + 0.999)))

def header(name):
    return 48 + CHAR * len(name)

def parse(text, ops):
    nodes, edges, unknown = {}, [], set()
    wires = [(a, p.strip('"'), b, q.strip('"')) for a, p, b, q in re.findall(r'^\s*\S+ ([\w-]+)(?:@([^\s>-]+|"[^"]*"))?->([\w-]+)(?:@("[^"]*"|\S+))?\s*$', text, re.M)]
    for line in re.findall(r'^\s*((?:input-slider|input-note|neuron|output-preview|output-action|output-export|variable|cluster|input-image) id=.*)$', text, re.M):
        kind = line.split()[0]
        ident = re.search(r'id="?([\w-]+)', line).group(1)
        if kind == "input-slider":
            label = re.search(r'label="([^"]*)"|label=(\S+)', line)
            label = label.group(1) or label.group(2)
            nodes[ident] = (clamp(max(header(label), 110)), height(2), [], ["number"])
        elif kind == "output-preview":
            nodes[ident] = (*PREVIEW, [""], [])
        elif kind == "neuron":
            op_id = re.search(r'neuron-kind="?([\w.]+)', line).group(1)
            listed = re.findall(r'"([^"]*)"', re.search(r'input-ports=\[([^\]]*)\]', line).group(1))
            op = ops.get(op_id)
            if op is None:
                unknown.add(op_id)
                op = {"name": op_id, "inputs": [], "outputs": [{"abbreviation": "result", "name": "result"}]}
            declared = [p for p in op["inputs"] if p["name"] != "*"]
            if op.get("variadicInput") or not declared:
                inputs = [(p, p) for p in listed]
            else:
                inputs = [(p["name"], p.get("abbreviation") or p.get("code") or p["name"]) for p in declared]
            for a, p, b, q in wires:
                if b == ident and q and q not in [i for i, _ in inputs]:
                    inputs.append((q, q))
            outputs = [(p["name"], p.get("abbreviation") or p["name"]) for p in op["outputs"]] or [("result", "result")]
            left = max((CHAR * len(label) for _, label in inputs), default=0)
            right = max(CHAR * len(label) for _, label in outputs) + 40
            ports = 16 + left + (12 if left else 0) + right
            rows = max(len(inputs) + bool(op.get("variadicInput")), len(outputs) + bool(op.get("variadicOutput")))
            nodes[ident] = (clamp(max(header(op["name"]), ports)), height(rows), [i for i, _ in inputs], [o for o, _ in outputs])
        else:
            raise SystemExit("unsupported widget " + kind)
    for a, p, b, q in wires:
        source, target = nodes[a], nodes[b]
        out = source[3].index(p) if p in source[3] else 0
        into = target[2].index(q) if q in target[2] else sum(1 for e in edges if e[2] == b)
        edges.append((a, out, b, into))
    return nodes, edges, unknown

def layering(nodes, edges):
    preds = {n: [e[0] for e in edges if e[2] == n] for n in nodes}
    succs = {n: [e[2] for e in edges if e[0] == n] for n in nodes}
    rank = {}
    def depth(n):
        if n not in rank:
            rank[n] = 1 + max((depth(p) for p in preds[n]), default=-1)
        return rank[n]
    for n in nodes:
        depth(n)
    for _ in nodes:
        for n in nodes:
            if succs[n]:
                low, high = 1 + max((rank[p] for p in preds[n]), default=-1), min(rank[s] for s in succs[n]) - 1
                if len(succs[n]) >= len(preds[n]):
                    rank[n] = max(low, high)
    return rank

def chains(rank, edges):
    dummies, segments = {}, []
    for index, (a, out, b, into) in enumerate(edges):
        previous, port = a, out
        for level in range(rank[a] + 1, rank[b]):
            dummy = ("~", a, out, level)
            dummies[dummy] = level
            segments.append((previous, port, dummy, 0))
            previous, port = dummy, 0
        segments.append((previous, port, b, into))
    return dummies, list(dict.fromkeys(segments))

def crossings(layers, segments):
    at = {n: i for layer in layers for i, n in enumerate(layer)}
    where = {n: l for l, layer in enumerate(layers) for n in layer}
    total = 0
    for level in range(len(layers) - 1):
        pairs = [((at[a], out), (at[b], into)) for a, out, b, into in segments if where[a] == level]
        total += sum(1 for i, p in enumerate(pairs) for q in pairs[i + 1:] if (p[0] < q[0] and p[1] > q[1]) or (p[0] > q[0] and p[1] < q[1]))
    return total

def median(values):
    values = sorted(values)
    middle = len(values) // 2
    return values[middle] if len(values) % 2 else (values[middle - 1] + values[middle]) / 2

def ordering(layers, segments):
    rng, best, score = random.Random(7), None, None
    def sweep(forward):
        for level in (range(1, len(layers)) if forward else range(len(layers) - 2, -1, -1)):
            at = {n: i for layer in layers for i, n in enumerate(layer)}
            def key(n):
                if forward:
                    values = [at[a] + out / 100 for a, out, b, into in segments if b == n]
                else:
                    values = [at[b] + into / 100 for a, out, b, into in segments if a == n]
                return median(values) if values else at[n]
            layers[level].sort(key=key)
    for attempt in range(60):
        if attempt:
            for layer in layers:
                rng.shuffle(layer)
        for step in range(12):
            sweep(step % 2 == 0)
            for layer in layers:
                for i in range(len(layer) - 1):
                    before = crossings(layers, segments)
                    layer[i], layer[i + 1] = layer[i + 1], layer[i]
                    if crossings(layers, segments) >= before:
                        layer[i], layer[i + 1] = layer[i + 1], layer[i]
            value = crossings(layers, segments)
            if score is None or value < score:
                best, score = [list(layer) for layer in layers], value
        if score == 0:
            break
    return best, score

def place(order, wanted, size, gap):
    offsets, total = [], 0
    for i, n in enumerate(order):
        if i:
            total += (size(order[i - 1]) + size(n)) / 2 + gap(order[i - 1], n)
        offsets.append(total)
    blocks = []
    for n, offset in zip(order, offsets):
        blocks.append([wanted[n] - offset, 1])
        while len(blocks) > 1 and blocks[-2][0] >= blocks[-1][0]:
            value, count = blocks.pop()
            blocks[-1] = [(blocks[-1][0] * blocks[-1][1] + value * count) / (blocks[-1][1] + count), blocks[-1][1] + count]
    base = [value for value, count in blocks for _ in range(count)]
    return {n: b + o for n, b, o in zip(order, base, offsets)}

def band(layers, segments, size):
    heights = lambda n: size[n][1]
    gap = lambda a, b: 16 if isinstance(a, tuple) or isinstance(b, tuple) else VGAP
    y = {}
    for layer in layers:
        y.update(place(layer, {n: 0 for n in layer}, heights, gap))
    for step in range(40):
        forward = step % 2 == 0
        for layer in (layers if forward else layers[::-1]):
            wanted = {}
            for n in layer:
                values = [y[a] for a, _, b, _ in segments if b == n] if forward else [y[b] for a, _, b, _ in segments if a == n]
                values = values or [y[b] for a, _, b, _ in segments if a == n] or [y[a] for a, _, b, _ in segments if b == n]
                wanted[n] = median(values) if values else y[n]
            y.update(place(layer, wanted, heights, gap))
    x, left = {}, 0
    for layer in layers:
        width = max(size[n][0] for n in layer)
        for n in layer:
            x[n] = left + width / 2
        left += width + HGAP
    top = min(y[n] - size[n][1] / 2 for n in y)
    bottom = max(y[n] + size[n][1] / 2 for n in y)
    return x, {n: v - top for n, v in y.items()}, left - HGAP, bottom - top

def layout(nodes, edges):
    rank = layering(nodes, edges)
    dummies, segments = chains(rank, edges)
    size = {n: (v[0], v[1]) for n, v in nodes.items()}
    size.update({d: (0, 8) for d in dummies})
    layers = [[] for _ in range(max(rank.values()) + 1)]
    for n, level in list(rank.items()) + list(dummies.items()):
        layers[level].append(n)
    layers, score = ordering(layers, segments)
    x, y, width, tall = band(layers, segments, size)
    rows = 1
    if width > 3 * tall and width > 800:
        rows = 2
        widths = [max(size[n][0] for n in layer) for layer in layers]
        cut = min(range(1, len(layers)), key=lambda c: max(sum(widths[:c]) + HGAP * (c - 1), sum(widths[c:]) + HGAP * (len(layers) - c - 1)))
        first, second = [set(n for layer in part for n in layer) for part in (layers[:cut], layers[cut:])]
        upper = band(layers[:cut], [s for s in segments if s[0] in first and s[2] in first], size)
        lower = band(layers[cut:], [s for s in segments if s[0] in second and s[2] in second], size)
        x, y = dict(upper[0]), dict(upper[1])
        x.update({n: v + max(0, upper[2] - lower[2]) / 2 for n, v in lower[0].items()})
        y.update({n: v + upper[3] + 2 * VGAP + 24 for n, v in lower[1].items()})
    real = list(nodes)
    cx = (min(x[n] - size[n][0] / 2 for n in real) + max(x[n] + size[n][0] / 2 for n in real)) / 2
    cy = (min(y[n] - size[n][1] / 2 for n in real) + max(y[n] + size[n][1] / 2 for n in real)) / 2
    return {n: (round(x[n] - cx), round(y[n] - cy)) for n in real}, rows, score

def check(nodes, edges, at, rows):
    hgap = vgap = 10 ** 9
    names = list(nodes)
    for i, a in enumerate(names):
        for b in names[i + 1:]:
            dx = abs(at[a][0] - at[b][0]) - (nodes[a][0] + nodes[b][0]) / 2
            dy = abs(at[a][1] - at[b][1]) - (nodes[a][1] + nodes[b][1]) / 2
            assert dx >= 0 or dy >= 0, f"overlap {a} {b}"
            if dy < 0:
                hgap = min(hgap, dx)
            if dx < 0:
                vgap = min(vgap, dy)
    back = [(a, b) for a, _, b, _ in edges if at[b][0] - nodes[b][0] / 2 <= at[a][0] + nodes[a][0] / 2]
    assert rows > 1 or not back, f"wire runs right to left {back}"
    wide = max(at[n][0] + nodes[n][0] / 2 for n in names) - min(at[n][0] - nodes[n][0] / 2 for n in names)
    tall = max(at[n][1] + nodes[n][1] / 2 for n in names) - min(at[n][1] - nodes[n][1] / 2 for n in names)
    return hgap, vgap, len(back), round(wide), round(tall)

ENTRY = re.compile(r'(?<![\w-])("?)([\w-]+)\1=\{x=(-?[\d.eE+-]+) y=(-?[\d.eE+-]+)\}')

def main():
    write = "--write" in sys.argv
    trees = [a for a in sys.argv[1:] if a != "--write"]
    ops = operators(trees[0])
    for path in sorted(os.path.relpath(p, trees[0]) for p in glob.glob(glob.escape(trees[0]) + "/" + PATTERN, recursive=True)):
        text = open(os.path.join(trees[0], path), encoding="utf-8").read()
        nodes, edges, unknown = parse(text, ops)
        at, rows, score = layout(nodes, edges)
        start = text.index("\nlayout={")
        end = text.index("\nsynapses", start) if text.find("\nsynapses", start) > 0 else len(text)
        seen = []
        def rewrite(m):
            seen.append(m.group(2))
            return f"{m.group(1)}{m.group(2)}{m.group(1)}={{x={at[m.group(2)][0]} y={at[m.group(2)][1]}}}"
        block = ENTRY.sub(rewrite, text[start:end])
        absent = [n for n in nodes if n not in seen]
        assert set(seen) <= set(nodes), f"{path}: layout names unknown widgets {set(seen) - set(nodes)}"
        if absent:
            close = block.rindex("}")
            entries = " ".join(f"{n}={{x={at[n][0]} y={at[n][1]}}}" for n in absent)
            block = block[:close].rstrip() + (" " if "\n  " not in block[:close].rstrip() else "\n  ") + entries + "\n" + block[close:]
            print("added layout entries", absent)
        result = text[:start] + block + text[end:]
        print(path.split("📚️examples/")[1].split("/")[0], "nodes", len(nodes), "rows", rows, "crossings", score, "hgap/vgap/back/w/h", check(nodes, edges, at, rows), "unknown", sorted(unknown) or "")
        if write:
            for tree in trees:
                target = os.path.join(tree, path)
                current = open(target, encoding="utf-8").read()
                assert current in (text, result), "tree differs " + target
                mode = stat.S_IMODE(os.stat(target).st_mode)
                os.chmod(target, mode | stat.S_IWUSR)
                with open(target, "w", encoding="utf-8", newline="") as handle:
                    handle.write(result)
                os.chmod(target, mode)

main()
