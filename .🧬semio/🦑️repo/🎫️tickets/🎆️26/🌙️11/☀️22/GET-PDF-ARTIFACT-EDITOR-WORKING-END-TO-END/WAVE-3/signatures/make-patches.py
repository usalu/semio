"""Writes the two signature patches from a modified copy of the PDF plugin: make-patches.py <pristine copy> <modified copy>."""
import difflib, filecmp, os, sys

orig, work = sys.argv[1], sys.argv[2]
prefix = "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/"
here = os.path.dirname(os.path.abspath(__file__))
root = os.path.abspath(os.path.join(here, *[".."] * 9))
progress = ("🖼️page/🔏️signatures/", "🖼️page/🔭️view/", "🖼️page/🧱️model/", "✏️editor/🦀️.rs", "🧰️kit/", "🫧️transient/", "👓️view-only/")
manifest_lines = {
    "✏️editor/💾️native-save/📦️packages/🦀️rust/Cargo.toml": ('semio-s-artifact-stdio-pdf-schema-4 = { path = "../../../../🧬️schema/📦️packages/🦀️rust" }\n', 'semio-s-artifact-stdio-pdf-signature = { path = "../../../../🔨️modules/🔏️signature/📦️packages/🦀️rust" }\n'),
}

def files(base):
    for folder, _, names in os.walk(base):
        if "📦️packages/🟦️typescript" in folder or "/target" in folder:
            continue
        for name in names:
            if name.endswith((".rs", ".json", ".toml")):
                yield os.path.relpath(os.path.join(folder, name), base)

patches = {"certification-roles": [], "check-progress": []}
for relative in sorted(set(files(orig)) | set(files(work))):
    before_path, after_path = os.path.join(orig, relative), os.path.join(work, relative)
    if os.path.exists(before_path) and os.path.exists(after_path) and filecmp.cmp(before_path, after_path, shallow=False):
        continue
    if relative.endswith("Cargo.toml"):
        key = next((key for key in manifest_lines if relative.endswith(key)), None)
        if key is None:
            continue
        anchor, added = manifest_lines[key]
        before = open(os.path.join(root, prefix, relative), encoding="utf-8").read()
        after = before.replace(anchor, anchor + added)
    else:
        before = open(before_path, encoding="utf-8").read() if os.path.exists(before_path) else ""
        after = open(after_path, encoding="utf-8").read() if os.path.exists(after_path) else ""
    name = "check-progress" if any(part in relative for part in progress) else "certification-roles"
    hunks = difflib.unified_diff(before.splitlines(True), after.splitlines(True), "a/" + prefix + relative if before else "/dev/null", "b/" + prefix + relative if after else "/dev/null")
    patches[name].append("".join(line if line.endswith("\n") else line + "\n\\ No newline at end of file\n" for line in hunks))

for name, parts in patches.items():
    open(os.path.join(here, name + ".patch"), "w", encoding="utf-8").write("".join(parts))
    print(name, len(parts))
