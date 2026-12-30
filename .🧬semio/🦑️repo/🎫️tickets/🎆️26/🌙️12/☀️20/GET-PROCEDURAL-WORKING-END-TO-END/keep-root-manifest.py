"""🧷️ Keeps this ticket's new crates in the root workspace manifest while other machines publish it; everything else is theirs.

Usage: python3 keep-root-manifest.py <repository root> [loop]
"""
import os, sys, time

root = sys.argv[1]
path = os.path.join(root, "Cargo.toml")
plugin = "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/"
crates = {
    "semio-plugin-original-actor-context": plugin + "🧬️guest-contract/🎟️original-actor-context/📦️packages/🦀️rust",
    "semio-plugin-original-turn-output": plugin + "⚛️reactor/🎟️context/🌉️call/📤️turn-output/📦️packages/🦀️rust",
}


def merge():
    text = merged = open(path, encoding="utf8").read()
    for name, folder in crates.items():
        if not os.path.exists(os.path.join(root, folder, "Cargo.toml")):
            continue
        if f'"{folder}",' not in merged:
            at = merged.index("members = [\n") + len("members = [\n")
            merged = merged[:at] + f'    "{folder}",\n' + merged[at:]
        if f"\n{name} = " not in merged:
            at = merged.index("\n[workspace.dependencies]\n") + len("\n[workspace.dependencies]\n")
            merged = merged[:at] + f'{name} = {{ path = "{folder}" }}\n' + merged[at:]
    if merged != text:
        with open(path + ".merge", "w", encoding="utf8") as output:
            output.write(merged)
        os.replace(path + ".merge", path)
        print(time.strftime("%T"), "merged again", flush=True)


merge()
while sys.argv[2:] == ["loop"]:
    time.sleep(5)
    merge()
