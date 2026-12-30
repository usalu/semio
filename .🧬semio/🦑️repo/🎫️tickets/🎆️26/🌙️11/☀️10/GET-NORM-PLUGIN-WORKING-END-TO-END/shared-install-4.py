"""📦️ The fourth shared installation: the read audit that tries choices, judged and installed with the machinery of the third one.

`sh shared-install-4.sh --check | --go | --back`, with the meaning of shared-install-3.py. The patch is Rust only, so --check runs the static checkers one at a time and a type check of the patched compliance crate and its tests in place of the Python and TypeScript twins.
"""
import os

HERE = os.path.dirname(os.path.abspath(__file__))
source = open(os.path.join(HERE, "shared-install-3.py"), encoding="utf-8").read()
TYPED = '''def twins(work, base, over, files):
    """🔎️ The type check of the patched compliance crate with its tests."""
    scratch = os.path.join(work, "typed")
    os.makedirs(scratch)
    code, out = run([sys.executable, "-I", "-B", os.path.join(HERE, "rustB-read-audit-typecheck.py"), HERE, os.path.join(HERE, PATCHES[0]), scratch], ROOT, 900)
    green = code == 0 and re.search(r"^0 errors, [1-9]", out, re.M) and "NOT CHECKED" not in out
    print(f"{'ok' if green else 'RED':11} type check: {out.strip().splitlines()[-1] if out.strip() else code}")
    return [] if green else [("type check", out[-3000:])]


def repeats(files):'''
for old, new in (
    ('PATCHES = ["rustB-drag-step.patch", "rustB-refusal-note.patch", "rustB-german-law.patch"]', 'PATCHES = ["rustB-read-audit.patch"]'),
    ("~/build-pause/shared-install-3", "~/build-pause/shared-install-4"),
    ('prefix="s3-"', 'prefix="s4-"'),
    ("ThreadPoolExecutor(2)", "ThreadPoolExecutor(1)"),
    (source[source.index("def twins("):source.index("def repeats(files):") + len("def repeats(files):")], TYPED),
):
    assert source.count(old) == 1, old[:60]
    source = source.replace(old, new)
exec(compile(source, os.path.join(HERE, "shared-install-3.py"), "exec"))
