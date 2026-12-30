"""📥️ usage: take-lists.py <check|take> <norm>…: matches the file list of each norm's report (sha256 prefixes below ✳️any) against live and copies the matches into ~/norm-frozen, naming every new import of a crate frozen lacks."""
import hashlib, os, re, shutil, sys

TICKET = os.path.dirname(os.path.abspath(__file__))
LIVE = TICKET[:TICKET.index("/.🧬semio/")] + "/✏️s/🔌️plugins/📕️norm/🗿️artifacts/"
FROZEN = os.path.expanduser("~/norm-frozen/✏️s/🔌️plugins/📕️norm/🗿️artifacts/")
KEEP = os.path.expanduser("~/norm-proof/before-last-round/")
ANY = "/🏅️standards/🔖️1/🪆️subsets/✳️any/"

def listing(norm):
    if norm == "en1991":
        return re.findall(r"^([0-9a-f]{12,64})  (.+?)\s*$", open(f"{TICKET}/en1991-files-2026-12-28.txt").read(), re.M)
    name = "unsafe-review-din4108-2026-12-24.md" if norm == "din4108" else f"norm-{norm}-2026-12-22.md"
    text = open(f"{TICKET}/{name}").read()
    last = text[max(match.start() for match in re.finditer(r"^## ", text, re.M)):]
    return [(digest, path) for path, digest in re.findall(r"^\|\s*`([^`]+)`[^|\n]*\|(?:[^|\n]*\|)?\s*`?([0-9a-f]{12,64})`?\s*\|", last, re.M)]

def crates(folder):
    found = set()
    for directory, names, files in os.walk(folder):
        names[:] = [name for name in names if name not in ("node_modules", "target", ".cache", "dist")]
        if "Cargo.toml" in files:
            found |= {name.replace("-", "_") for name in re.findall(r'^name = "([^"]+)"', open(os.path.join(directory, "Cargo.toml")).read(), re.M)}
    return found

mode = sys.argv[1]
have = crates(FROZEN) | crates(os.path.expanduser("~/norm-frozen/✏️s/🔌️plugins/📕️norm"))
for norm in sys.argv[2:]:
    folder = next(name for name in os.listdir(FROZEN) if name.endswith(norm))
    rows, taken, problems = listing(norm), 0, []
    for digest, path in rows:
        relative = folder + (ANY + path if not path.startswith("🏅️") else "/" + path)
        source, target = LIVE + relative, FROZEN + relative
        if not os.path.exists(source):
            problems.append(("absent", path))
            continue
        actual = hashlib.sha256(open(source, "rb").read()).hexdigest()
        if not actual.startswith(digest):
            problems.append(("sum", path, actual[:12], digest[:12]))
            continue
        if path.endswith(".rs"):
            imports = lambda file: set(re.findall(r"\bsemio_[a-z0-9_]+(?=::)", open(file).read())) if os.path.exists(file) else set()
            unknown = {name for name in imports(source) - imports(target) if name.startswith("semio_s_") and name not in have}
            if unknown:
                problems.append(("import", path, sorted(unknown)))
        if mode == "take":
            if os.path.exists(target) and not os.path.exists(KEEP + relative):
                os.makedirs(os.path.dirname(KEEP + relative), exist_ok=True)
                shutil.copy2(target, KEEP + relative)
            os.makedirs(os.path.dirname(target), exist_ok=True)
            shutil.copy(source, target)
        taken += 1
    print(norm, "rows", len(rows), "matched", taken, "problems", len(problems))
    for problem in problems[:12]:
        print("   ", *problem)
