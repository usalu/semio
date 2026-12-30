"""🧭️ Sorts the layout entries of the single-line assets and restates the hex column in the keyboard navigation fixture.

Usage: python3 update-fixtures.py TREE..."""
import glob, json, os, re, stat, sys

BASE = "✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d/🏅️standards/🔖️1/🪆️subsets/✳️any"
ENTRY = re.compile(r'[\w-]+=\{x=-?\d+ y=-?\d+\}')

def write(path, text):
    mode = stat.S_IMODE(os.stat(path).st_mode)
    os.chmod(path, mode | stat.S_IWUSR)
    with open(path, "w", encoding="utf-8", newline="") as handle:
        handle.write(text)
    os.chmod(path, mode)

for tree in sys.argv[1:]:
    root = glob.escape(os.path.join(tree, BASE))
    for path in glob.glob(root + "/📚️examples/*/🖼️assets/*/*.dsl.semio"):
        text = open(path, encoding="utf-8").read()
        result = re.sub(r'(\nlayout=\{\s*)((?:' + ENTRY.pattern + r'\s*)+)(\})', lambda m: m.group(1) + " ".join(sorted(ENTRY.findall(m.group(2)), key=lambda e: e.split("=")[0])) + "\n" + m.group(3), text)
        if result != text:
            write(path, result)
            print("sorted", path.split("📚️examples/")[1].split("/")[0])
    hex_path = glob.glob(root + "/📚️examples/🍄️hexagonal-mushroom-column/🖼️assets/*/*.dsl.semio")[0]
    at = {n: (int(x), int(y)) for n, x, y in re.findall(r'([\w-]+)=\{x=(-?\d+) y=(-?\d+)\}', open(hex_path, encoding="utf-8").read())}
    path = os.path.join(tree, BASE, "🧪️tests/🧫️fixtures/🧭️graph-keyboard-navigation.json")
    text = open(path, encoding="utf-8").read()
    text = re.sub(r'\{ "id": "([\w-]+)", "x": [^,]+, "y": [^ ]+ \}', lambda m: f'{{ "id": "{m.group(1)}", "x": {at[m.group(1)][0]}, "y": {at[m.group(1)][1]} }}', text)
    widgets = [node["id"] for node in json.loads(text)["graph"]["nodes"]]
    order = sorted(widgets, key=lambda n: (*at[n], widgets.index(n)))
    wires = json.loads(text)["graph"]["wires"]
    text = re.sub(r'"keyboardOrder": \[[^\]]*\]', '"keyboardOrder": ' + json.dumps(order), text)
    def step(current, verb):
        if verb in ("next", "previous"):
            if current is None:
                return order[0 if verb == "next" else -1]
            return order[(order.index(current) + (1 if verb == "next" else -1)) % len(order)]
        near = [w["from"] if verb == "upstream" else w["to"] for w in wires if (w["to"] if verb == "upstream" else w["from"]) == current]
        return min(near, key=order.index) if near else current
    text = text.replace("takes the first candidate in reading order, not in wire order", "takes the first candidate in reading order")
    for walk in json.loads(text)["walks"]:
        current = walk["start"][0].split("@")[0] if walk["start"] else None
        start = text.index(f'"name": "{walk["name"]}"')
        end = text.find('"name":', start + 8)
        end = len(text) if end < 0 else end
        expected = []
        for item in walk["steps"]:
            current = step(current, item["step"])
            expected.append(current)
        values = iter(expected)
        text = text[:start] + re.sub(r'"expected": \["[\w-]+"\]', lambda m: f'"expected": ["{next(values)}"]', text[start:end]) + text[end:]
    json.loads(text)
    write(path, text)
    print("keyboardOrder", order)
    for walk in json.loads(text)["walks"]:
        print(" ", walk["start"], [s["expected"][0] for s in walk["steps"]])
