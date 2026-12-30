"""🚥️ Adds semio-framework-repo-outcome to the workspace and the lock. `--apply` writes; without it only checks."""
import pathlib, sys

root = pathlib.Path.cwd()
member = '    "🧰️framework/🛍️products/🦑️repo/🔨️modules/⌨️cli/🚥️outcome/📦️packages/🦀️rust",\n'
anchor = '    "🧰️framework/🛍️products/🦑️repo/🔨️modules/⌨️cli/📡️event-stream/📦️packages/🦀️rust",\n'
name = "semio-framework-repo-outcome"
package = f'[[package]]\nname = "{name}"\nversion = "0.1.0"\ndependencies = [\n "semio-framework-runtime-language",\n "serde_json",\n]\n\n'


def wire(file, new, before, present):
    path = root / file
    text = path.read_text(encoding="utf8")
    if present in text:
        return print(file, "already wired")
    assert text.count(before) == 1, (file, before)
    if "--apply" in sys.argv:
        path.write_text(text.replace(before, new + before), encoding="utf8")
    print(file, "wired before" if "--apply" in sys.argv else "can be wired before", before.split()[-1])


lock = (root / "Cargo.lock").read_text(encoding="utf8").splitlines()
later = next(line for line in lock if line.startswith('name = "') and line.split('"')[1] > name)
wire("Cargo.toml", member, anchor, member)
wire("Cargo.lock", package, f"[[package]]\n{later}\n", f'name = "{name}"\n')
