import hashlib, json, os, random, sys

MAXIMUM_FILES = 512
MAXIMUM_CLIMB = 3
MINIMUM_SEGMENTS = 3
VERSION = "tree-v1"


def utf16(text):
    return text.encode("utf-16-be")


def inside(name, directory):
    return name.startswith(directory + "/")


def parent(name):
    cut = name.rfind("/")
    return name[: max(cut, 0)]


def foldable(directory):
    return len([part for part in directory.split("/") if part != ""]) >= MINIMUM_SEGMENTS


def ordered(names):
    return sorted(set(names), key=utf16)


def outermost(directories):
    return [d for d in directories if not any(o != d and inside(d, o) for o in directories)]


def fold(files, directories):
    folded = outermost(ordered(directories))
    rest = [n for n in ordered(files) if not any(inside(n, d) for d in folded)]
    level = 0
    while len(rest) > MAXIMUM_FILES and level <= MAXIMUM_CLIMB:
        counts = {}
        for name in rest:
            directory = parent(name)
            for _ in range(level):
                directory = parent(directory)
            if foldable(directory):
                counts[directory] = counts.get(directory, 0) + 1
        best = None
        for directory in sorted(counts, key=utf16):
            if counts[directory] >= 2 and (best is None or counts[directory] > counts[best]):
                best = directory
        if best is None:
            level += 1
            continue
        folded = outermost(ordered(folded + [best]))
        rest = [n for n in rest if not inside(n, best)]
    return {"files": rest, "directories": folded}


def tree(directory):
    if not os.path.exists(directory):
        return hashlib.sha256(json.dumps([VERSION, "absent"], separators=(",", ":"), ensure_ascii=False).encode("utf-8")).hexdigest()
    rows = []
    for base, names, files in os.walk(directory):
        for file in files:
            path = os.path.join(base, file)
            relative = os.path.relpath(path, directory).replace(os.sep, "/")
            with open(path, "rb") as handle:
                rows.append([relative, hashlib.sha256(handle.read()).hexdigest()])
    rows.sort(key=lambda row: utf16(row[0]))
    return hashlib.sha256(json.dumps([VERSION, rows], separators=(",", ":"), ensure_ascii=False).encode("utf-8")).hexdigest()


def generated(seed):
    rng = random.Random(seed)
    roots = ["@@semio-ws@@", "@@semio-cwd@@", "/x"]
    names = ["a", "b", "c", "🧪", "d", "e"]
    files = []
    for _ in range(rng.randint(0, 900)):
        depth = rng.randint(1, 5)
        files.append(rng.choice(roots) + "".join("/" + rng.choice(names) + str(rng.randint(0, 6)) for _ in range(depth)))
    directories = [rng.choice(roots) + "/" + rng.choice(names) + str(rng.randint(0, 6)) + "/" + rng.choice(names) for _ in range(rng.randint(0, 3))]
    return {"files": files, "directories": directories}


def main():
    request = json.load(sys.stdin)
    if request["kind"] == "fold":
        print(json.dumps([fold(case["files"], case["directories"]) for case in request["cases"]], ensure_ascii=False))
    elif request["kind"] == "generated":
        cases = [generated(seed) for seed in request["seeds"]]
        print(json.dumps([{"case": case, "result": fold(case["files"], case["directories"])} for case in cases], ensure_ascii=False))
    elif request["kind"] == "tree":
        print(json.dumps([tree(path) for path in request["paths"]]))


main()
