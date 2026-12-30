"""🧷️ Keeps this ticket's three changes in the framework workspace manifest while other machines publish it: the two deleted companion crates stay out, the diagnostic dependency stays in; everything else is theirs.

Usage: python3 keep-framework-manifest.py <repository root> [loop]
"""
import os, sys, time

path = os.path.join(sys.argv[1], "🧰️framework/Cargo.toml")
members = ("🔨️modules/🧊️3d/📐️brep/⚙️engine/🧪️tests/🥣️companion/📦️packages/🦀️rust", "🔨️modules/🧊️3d/🥽️mesh/📄️document/🧪️tests/🥣️companion/📦️packages/🦀️rust")
crates = os.path.join(os.path.dirname(os.path.abspath(__file__)), "framework-crates.txt")
section = '    [workspace.dependencies.semio-framework-diagnostic]\n    path = "🔨️modules/⚠️diagnostic/📦️packages/🦀️rust"\n'


def merge():
    text = open(path, encoding="utf8").read()
    lines = [line for line in text.splitlines(keepends=True) if not any(line.strip() == f'"{member}",' for member in members if not os.path.exists(os.path.join(sys.argv[1], "🧰️framework", member, "Cargo.toml")))]
    merged = "".join(lines)
    if "[workspace.dependencies.semio-framework-diagnostic]" not in merged:
        at = merged.index("    [workspace.dependencies.")
        merged = merged[:at] + section + "\n" + merged[at:]
    for name, folder in (line.split(" ", 1) for line in open(crates, encoding="utf8").read().splitlines() if line.strip()):
        if not os.path.exists(os.path.join(sys.argv[1], "🧰️framework", folder, "Cargo.toml")):
            continue
        if f'"{folder}",' not in merged:
            at = merged.index("members = [\n") + len("members = [\n")
            merged = merged[:at] + f'        "{folder}",\n' + merged[at:]
        if f"[workspace.dependencies.{name}]" not in merged:
            at = merged.index("    [workspace.dependencies.")
            merged = merged[:at] + f'    [workspace.dependencies.{name}]\n    path = "{folder}"\n\n' + merged[at:]
    if merged != text:
        with open(path + ".merge", "w", encoding="utf8") as output:
            output.write(merged)
        os.replace(path + ".merge", path)
        print(time.strftime("%T"), "merged again", flush=True)


merge()
while sys.argv[2:] == ["loop"]:
    time.sleep(5)
    merge()
