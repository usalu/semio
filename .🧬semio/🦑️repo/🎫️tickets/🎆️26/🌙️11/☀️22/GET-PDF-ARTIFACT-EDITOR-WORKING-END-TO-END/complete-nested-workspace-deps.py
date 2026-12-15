'''🧩 Lists the inherited dependencies a nested Cargo workspace lacks and copies them from its parent workspace, rebasing paths.
Usage: python -I complete-nested-workspace-deps.py <nested-workspace-dir> <parent-workspace-dir> [--write]'''
import os
import sys
import tomllib


def inherited(manifest):
    '''🔎 Names every dependency a member manifest takes with `workspace = true`.'''
    sections = [manifest] + list(manifest.get("target", {}).values())
    return {name for section in sections for kind in ("dependencies", "dev-dependencies", "build-dependencies") for name, value in section.get(kind, {}).items() if isinstance(value, dict) and value.get("workspace")}


def literal(value):
    '''🖋 Writes a TOML scalar or array.'''
    if isinstance(value, bool):
        return "true" if value else "false"
    if isinstance(value, list):
        return "[" + ", ".join(literal(item) for item in value) + "]"
    return '"' + str(value) + '"'


def main(nested, parent, write):
    '''🧮 Reports the missing entries and, with --write, inserts them before the workspace lints.'''
    own = tomllib.load(open(os.path.join(nested, "Cargo.toml"), "rb"))
    upstream = tomllib.load(open(os.path.join(parent, "Cargo.toml"), "rb"))["workspace"]["dependencies"]
    have = own["workspace"].get("dependencies", {})
    needed = set().union(*(inherited(tomllib.load(open(os.path.join(nested, member, "Cargo.toml"), "rb"))) for member in own["workspace"]["members"]))
    lines = []
    for name in sorted(needed - set(have)):
        if name not in upstream:
            raise SystemExit(f"{name} is inherited but declared in neither workspace")
        value = upstream[name]
        if isinstance(value, str):
            lines.append(f'{name} = "{value}"')
            continue
        value = dict(value)
        if "path" in value:
            value["path"] = os.path.relpath(os.path.normpath(os.path.join(parent, value["path"])), nested)
        lines.append(name + " = { " + ", ".join(f"{key} = {literal(item)}" for key, item in value.items()) + " }")
    print("\n".join(lines) or "complete")
    if write and lines:
        path = os.path.join(nested, "Cargo.toml")
        text = open(path).read()
        anchor = "\n[workspace.lints.rust]"
        if text.count(anchor) != 1:
            raise SystemExit("workspace lints anchor not found exactly once")
        open(path, "w").write(text.replace(anchor, "\n" + "\n".join(lines) + "\n" + anchor, 1))


if __name__ == "__main__":
    main(sys.argv[1], sys.argv[2], "--write" in sys.argv[3:])
