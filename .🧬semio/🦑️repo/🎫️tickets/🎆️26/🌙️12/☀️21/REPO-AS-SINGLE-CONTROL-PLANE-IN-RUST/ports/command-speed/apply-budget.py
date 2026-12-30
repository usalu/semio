"""🚥️ Turn-7 start-up budget test: new files from budget-files/ and one test target, nothing written when anything no longer fits. Apply after apply.py, apply-local.py, apply-reads.py, apply-claims.py, apply-reading.py, apply-tasks.py. Usage: python3 apply-budget.py [--check]"""
import os, sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = HERE
while not os.path.exists(os.path.join(ROOT, "CLAUDE.md")):
    ROOT = os.path.dirname(ROOT)
CLI = "🧰️framework/🛍️products/🦑️repo/🔨️modules/⌨️cli/"
TARGET = CLI + "🧪️tests/🚥️start-budget/"
MANIFEST = CLI + "📦️packages/🦀️rust/Cargo.toml"
FILES = ["🔣️.json", "🧬️schema/🔣️.json", "🦀️.rs", "🔬️trace.c", "🟦️.test.ts"]
ANCHOR = 'name = "raw-verb-help"\npath = "../../🧪️tests/🧰️raw-verb-help/🦀️.rs"\n'
ENTRY = '\n[[test]]\nname = "start-budget"\npath = "../../🧪️tests/🚥️start-budget/🦀️.rs"\n'
NEEDED = [
    (CLI + "🧪️tests/🚦️native-startup/🔣️.json", '"rows"', "the native start-up cases"),
    ("🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🧷️sidecars/🕸️mesh/🛰️ensure/🦀️.rs", "pub fn ensure_beside", "apply.py"),
    ("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📖️texts/🔣️.json", "command.read-needs-planner.inputs", "apply-reading.py"),
]


def read(path):
    with open(path, encoding="utf-8", newline="") as handle:
        return handle.read()


def main():
    check = "--check" in sys.argv[1:]
    writes, problems = {}, []
    for path, mark, owner in NEEDED:
        if not os.path.exists(os.path.join(ROOT, path)) or mark not in read(os.path.join(ROOT, path)):
            (print if check else problems.append)(f"needs first: {owner}")
    for name in FILES:
        content = read(os.path.join(HERE, "budget-files", name))
        target = os.path.join(ROOT, TARGET + name)
        if len(TARGET + name) > 256:
            problems.append(f"{TARGET + name}: path over 256")
        if not os.path.exists(target):
            writes[TARGET + name] = content
        elif read(target) != content:
            problems.append(f"{TARGET + name}: exists with other content")
    manifest = read(os.path.join(ROOT, MANIFEST))
    if ENTRY not in manifest:
        if manifest.count(ANCHOR) != 1:
            problems.append(f"{MANIFEST}: expected one raw-verb-help target, found {manifest.count(ANCHOR)}")
        writes[MANIFEST] = manifest.replace(ANCHOR, ANCHOR + ENTRY)
    for problem in problems:
        print(problem)
    if problems:
        sys.exit(1)
    for path, content in writes.items():
        print(("would write " if check else "wrote ") + path)
        if not check:
            os.makedirs(os.path.dirname(os.path.join(ROOT, path)), exist_ok=True)
            with open(os.path.join(ROOT, path), "w", encoding="utf-8", newline="") as handle:
                handle.write(content)


main()
