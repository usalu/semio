"""🔒 Apply the verified local XLSX viewer projection edge without changing other lock data."""

import argparse
import os
import re
import tempfile
import tomllib
from pathlib import Path


WORKSPACE = Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx")
BASE = WORKSPACE / "🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base"
BASE_NAME = "semio-s-artifact-stdio-xlsx-base"
VIEWER_NAME = "semio-s-artifact-stdio-xlsx-viewer-projection"


def manifest(path):
    return tomllib.loads(path.read_text(encoding="utf-8"))


def viewer_package():
    workspace = manifest(WORKSPACE / "Cargo.toml")["workspace"]
    base = BASE / "📦️packages/🦀️rust/Cargo.toml"
    viewer = (base.parent / manifest(base)["dependencies"][VIEWER_NAME]["path"] / "Cargo.toml").resolve()
    declared = manifest(viewer)
    assert declared["package"]["name"] == VIEWER_NAME
    assert viewer.parent.relative_to(WORKSPACE.resolve()).as_posix() in workspace["members"]
    assert declared["package"]["version"] == {"workspace": True}
    for name, dependency in declared["dependencies"].items():
        if dependency.get("workspace"):
            dependency = workspace["dependencies"][name]
            owner = WORKSPACE
        else:
            owner = viewer.parent
        assert manifest(owner / dependency["path"] / "Cargo.toml")["package"]["name"] == name
    return {"name": VIEWER_NAME, "version": workspace["package"]["version"], "dependencies": sorted(declared["dependencies"])}


def candidate(text, viewer):
    before = tomllib.loads(text)
    packages = before["package"]
    base = [package for package in packages if package["name"] == BASE_NAME]
    assert len(base) == 1 and "source" not in base[0]
    for dependency in viewer["dependencies"]:
        rows = [package for package in packages if package["name"] == dependency]
        assert len(rows) == 1 and "source" not in rows[0], dependency
    existing = [package for package in packages if package["name"] == VIEWER_NAME]
    if existing:
        assert existing == [viewer] and VIEWER_NAME in base[0]["dependencies"]
        return text

    base_dependencies = base[0]["dependencies"]
    assert VIEWER_NAME not in base_dependencies
    base_dependencies.append(VIEWER_NAME)
    base_dependencies.sort()
    lines = "".join(f' "{dependency}",\n' for dependency in base_dependencies)
    base_pattern = r'(\[\[package\]\]\nname = "' + BASE_NAME + r'"\nversion = "[^"\n]+"\ndependencies = \[\n).*?(\n?\])'
    text, changed = re.subn(base_pattern, lambda match: match[1] + lines + "]", text, count=1, flags=re.S)
    assert changed == 1
    first_later = next(index for index, package in enumerate(packages) if package["name"] > VIEWER_NAME)
    later_name = packages[first_later]["name"]
    position = text.index(f'[[package]]\nname = "{later_name}"\n')
    viewer_lines = "".join(f' "{dependency}",\n' for dependency in viewer["dependencies"])
    entry = f'[[package]]\nname = "{VIEWER_NAME}"\nversion = "{viewer["version"]}"\ndependencies = [\n{viewer_lines}]\n\n'
    text = text[:position] + entry + text[position:]
    packages.insert(first_later, viewer)
    assert tomllib.loads(text) == before
    return text


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--write", action="store_true")
    parser.add_argument("locks", nargs="+", type=Path)
    options = parser.parse_args()
    viewer = viewer_package()
    updates = []
    for lock in options.locks:
        data = lock.read_bytes()
        newline = "\r\n" if b"\r\n" in data else "\n"
        next_text = candidate(data.decode().replace("\r\n", "\n"), viewer)
        after = next_text.replace("\n", newline).encode()
        if data != after:
            updates.append((lock, data, after))
    for lock, before, after in updates:
        if options.write:
            temporary = None
            try:
                with tempfile.NamedTemporaryFile(dir=lock.parent, delete=False) as output:
                    temporary = Path(output.name)
                    output.write(after)
                temporary.chmod(lock.stat().st_mode & 0o777)
                assert lock.read_bytes() == before, f"concurrent update at {lock}"
                os.replace(temporary, lock)
            finally:
                if temporary is not None:
                    temporary.unlink(missing_ok=True)
        print(f"{'updated' if options.write else 'verified candidate'} {lock}")
    print(f"{len(updates)} changes across {len(options.locks)} locks")


if __name__ == "__main__":
    main()
