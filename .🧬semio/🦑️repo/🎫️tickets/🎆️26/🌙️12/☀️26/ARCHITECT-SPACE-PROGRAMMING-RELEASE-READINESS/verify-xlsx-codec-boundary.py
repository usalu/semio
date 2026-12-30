"""Check the Architect dependency boundary in the two published Cargo locks."""

import json
import tomllib
from pathlib import Path


def dependency_names(lock, package):
    pending = [package]
    visited = set()
    while pending:
        name = pending.pop()
        if name in visited:
            continue
        visited.add(name)
        pending.extend(lock.get(name, ()))
    return visited


def main():
    contract = json.loads(Path(__file__).with_name("xlsx-codec-boundary.json").read_text())
    root = Path.cwd()
    program = next(root.glob("✏️s/🔌*/🏛*/🗿*/🏛*/Cargo.lock"))
    hub = root / "🌎️hub/Cargo.lock"
    errors = []
    for path, entry in zip((hub, program), contract["entryPoints"], strict=True):
        lock = tomllib.loads(path.read_text())
        graph = {
            package["name"]: [dependency.split()[0] for dependency in package.get("dependencies", ())]
            for package in lock["package"]
            if package["name"].startswith("semio-")
        }
        reachable = dependency_names(graph, entry)
        for key, names in (("missing", set(contract["required"]) - reachable),
                           ("unexpected", set(contract["excluded"]) & reachable)):
            if names:
                errors.append(f"{entry}: {key} {', '.join(sorted(names))}")
        print(f"{entry}: {sum(name.startswith('semio-s-artifact-stdio-xlsx') for name in reachable)} XLSX packages")
    if errors:
        raise SystemExit("\n".join(errors))


if __name__ == "__main__":
    main()
