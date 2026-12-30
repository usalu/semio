"""📦️ The fifth shared installation: the remedy law on open evidence rows and its test, choice grips on yes or no fields (Rust, TypeScript, shared cases) and the German decimal comma of dimension labels, judged and installed with the machinery of the third one; --go also writes the shared files into ~/norm-frozen and --back takes them out again.

`sh shared-install-5.sh --check | --go | --back`, with the meaning of shared-install-3.py. --check adds a type check of the three changed crates with their unit tests.
"""
import json, os, sys

HERE = os.path.dirname(os.path.abspath(__file__))
source = open(os.path.join(HERE, "shared-install-3.py"), encoding="utf-8").read()
TYPED = '''def twins(work, base, over, files):
    """🔎️ The Python and TypeScript twins with the replay of the shared grip cases, then the type check of the changed crates."""
    replay = NORM + "/📇️registry/🧬️contract/🖥️app-surface/🕹️direct-manipulation/🧪️tests/🔬️unit/🟦️.ts"
    broken = every_twin(work, base, over, files + [replay])
    scratch = os.path.join(work, "typed")
    os.makedirs(scratch)
    code, out = run([sys.executable, "-I", "-B", os.path.join(HERE, "shared-install-5-typecheck.py"), HERE, over, scratch, *files], ROOT, 1800)
    green = code == 0 and re.search(r"^0 errors, [1-9]", out, re.M) and "NOT CHECKED" not in out
    print(f"{'ok' if green else 'RED':11} type check: {out.strip().splitlines()[-1] if out.strip() else code}")
    return broken + ([] if green else [("type check", out[-3000:])])


def every_twin(work, base, over, files):'''
FROZEN_TOO = '''def mirrored():
    """🧊️ --go, then the same shared files into the frozen tree; refuses first when one of them differs there already."""
    if moved := foreign(touched()):
        refuse("differs from the frozen tree already: " + ", ".join(moved))
    go()
    record = json.load(open(INSTALLED))
    names = shared([f for f, (old, new) in record["files"].items() if old != new])
    write([(os.path.join(NORM, name), os.path.join(FROZEN, NORM, name)) for name in names])
    print(f"written into the frozen tree: {len(names)}")


def unmirrored():
    """↩️ --back, then the files of the frozen tree that still hold what --go wrote there get their old content."""
    if not os.path.isfile(INSTALLED):
        refuse("nothing is installed")
    record = json.load(open(INSTALLED))
    back()
    before = os.path.join(record["stamp"], "before")
    pairs = []
    for f, (old, new) in record["files"].items():
        if old == new or not shared([f]):
            continue
        target = os.path.join(FROZEN, f)
        if digest(target) == new:
            pairs.append((os.path.join(before, f) if old else None, target))
        elif digest(target) != old:
            print(f"left alone, changed in the frozen tree since --go: {f}")
    write(pairs)
    print(f"restored in the frozen tree: {len(pairs)}")


actions = {"--check": check, "--go": mirrored, "--back": unmirrored}'''
for old, new in (
    ('PATCHES = ["rustB-drag-step.patch", "rustB-refusal-note.patch", "rustB-german-law.patch"]', 'PATCHES = ["en1990-remedy-law.patch", "en1990-remedy-law-test.patch", "choice-yes-no.patch", "design-case-dimension-comma.patch"]'),
    ("~/build-pause/shared-install-3", "~/build-pause/shared-install-5"),
    ('prefix="s3-"', 'prefix="s5-"'),
    ("ThreadPoolExecutor(2)", "ThreadPoolExecutor(1)"),
    ("def twins(work, base, over, files):", TYPED),
    ('actions = {"--check": check, "--go": go, "--back": back}', FROZEN_TOO),
):
    assert source.count(old) == 1, old[:60]
    source = source.replace(old, new)
exec(compile(source, os.path.join(HERE, "shared-install-3.py"), "exec"))
