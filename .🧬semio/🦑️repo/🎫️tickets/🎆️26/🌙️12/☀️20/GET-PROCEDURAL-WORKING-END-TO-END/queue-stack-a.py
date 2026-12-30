"""🧮️ Queues the native verification of stack A in stages, each job with a name that sorts in run order.

Usage: python3 queue-stack-a.py <components | compile | test> [show]
components: the code that goes into the 13 components; compile and test: the commands of TESTS-A.md, solids first.
"""
import glob, json, os, re, shlex, sys

here = os.path.dirname(os.path.abspath(__file__))
root = os.path.abspath(os.path.join(here, *[".."] * 7))
stage, show = sys.argv[1], sys.argv[2:] == ["show"]
first = ("🧰️framework", "🧊️generation3d", "📐️brep", "✏️s", ".", "🌀️generation2d", "🖍️draw")


def package(folder):
    return re.search(r'^name = "([^"]+)"', open(os.path.join(folder, "Cargo.toml"), encoding="utf8").read(), re.M)


def components():
    yield "0", ["check", "🌎️hub", "-p", "semio-hub-procedural-component", "-p", "semio-hub-flow-component", "-p", "semio-hub-playbook-component"]
    folders = glob.glob(os.path.join(root, "✏️s/🔌️plugins/🌊️flow/🧩️extensions/*/")) + glob.glob(os.path.join(root, "✏️s/🔌️plugins/📖️playbook/🧩️extensions/*/"))
    for folder in sorted(folders, key=lambda path: (not path.rstrip("/").endswith(("📐️brep", "🖍️draw")), path)):
        if os.path.exists(os.path.join(folder, "Cargo.toml")):
            yield "1", ["check", os.path.relpath(folder, root)] + (["-p", package(folder)[1]] if package(folder) else ["--workspace"])


def listed(verb):
    seen = set()
    for number, name in enumerate(("generation3d-next/TESTS-A.md", "native-tests-2d.md")):
        for line in open(os.path.join(here, name), encoding="utf8"):
            if line.startswith("python3 ") and f' {verb} "' in line:
                arguments = shlex.split(line)[2:]
                if tuple(arguments) not in seen:
                    seen.add(tuple(arguments))
                    rank = next((place for place, end in enumerate(first) if arguments[1].endswith(end)), len(first))
                    yield f"{number}{rank}", arguments


rows = list(components() if stage == "components" else listed({"compile": "check", "test": "test"}[stage]))
letter = {"components": "A", "compile": "B", "test": "C"}[stage]
for number, (rank, arguments) in enumerate(sorted(rows, key=lambda row: row[0])):
    name = f"stack-{letter}{number:03d}"
    print(name, arguments[0], arguments[1], arguments.count("-p"), "crates", " ".join(part for part in arguments[2:] if part.startswith("--")))
    if not show:
        with open(os.path.join(here, "🗑️generated", "jobs", name + ".part"), "w", encoding="utf8") as output:
            json.dump(arguments, output, ensure_ascii=False)
        os.replace(output.name, output.name[:-5] + ".job")
