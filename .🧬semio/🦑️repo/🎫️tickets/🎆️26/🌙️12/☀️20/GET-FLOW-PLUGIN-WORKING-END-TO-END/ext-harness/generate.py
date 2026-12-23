"""🧰️ Writes one Cargo workspace whose members build the Flow extension crates from their original sources, so shared dependencies compile once."""
import os, re

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.abspath(os.path.join(HERE, *[".."] * 8))
EXTENSIONS = os.path.join(ROOT, "✏️s/🔌️plugins/🌊️flow/🧩️extensions")
CRATES = {"math": "🧮️math", "primitive": "🔤️primitive", "text": "📝️text", "list": "📃️list", "logic": "🧠️logic", "dictionary": "📖️dictionary", "bim": "🏗️bim", "draw": "🖍️draw"}
PACKAGES = {os.path.join(EXTENSIONS, folder, "📦️packages/🦀️rust"): name for name, folder in CRATES.items()}


def relocate(line, source, target):
    def path(match):
        absolute = os.path.normpath(os.path.join(source, match.group(1)))
        return 'path = "%s"' % os.path.relpath(os.path.join(HERE, PACKAGES[absolute]) if absolute in PACKAGES else absolute, target)

    return re.sub(r'path\s*=\s*"([^"]+)"', path, line)


def inherited(name, extension, target):
    manifest = open(os.path.join(extension, "Cargo.toml")).read()
    table = re.search(r"^\[workspace\.dependencies\.%s\]\n((?:(?!\[).*\n?)*)" % re.escape(name), manifest, re.M)
    if table:
        fields = [line.strip() for line in table.group(1).splitlines() if line.strip()]
    else:
        inline = re.search(r"^%s\s*=\s*(.+)$" % re.escape(name), manifest, re.M)
        value = inline.group(1).strip()
        fields = [value.strip("{} ")] if value.startswith("{") else ["version = " + value]
    return relocate("%s = { %s }" % (name, ", ".join(fields)), extension, target)


for name, folder in CRATES.items():
    extension = os.path.join(EXTENSIONS, folder)
    package = os.path.join(extension, "📦️packages/🦀️rust")
    target = os.path.join(HERE, name)
    lines, section = [], ""
    for line in open(os.path.join(package, "Cargo.toml")).read().splitlines():
        if line.startswith("["):
            section = line
        if section == "[lints]" or section.startswith("[package.metadata"):
            continue
        if line.startswith("workspace = "):
            line = 'workspace = ".."'
        match = re.match(r"^([A-Za-z0-9_-]+)(\.workspace\s*=\s*true|\s*=\s*\{\s*workspace\s*=\s*true\s*\})\s*$", line)
        if match and section != "[package]":
            line = inherited(match.group(1), extension, target)
        lines.append(relocate(line, package, target))
    os.makedirs(target, exist_ok=True)
    open(os.path.join(target, "Cargo.toml"), "w").write("\n".join(lines) + "\n")

members = ", ".join('"%s"' % name for name in CRATES)
open(os.path.join(HERE, "Cargo.toml"), "w").write('[workspace]\nresolver = "2"\nmembers = [%s]\n\n[workspace.package]\nversion = "0.1.0"\nedition = "2021"\nrust-version = "1.95"\n' % members)
