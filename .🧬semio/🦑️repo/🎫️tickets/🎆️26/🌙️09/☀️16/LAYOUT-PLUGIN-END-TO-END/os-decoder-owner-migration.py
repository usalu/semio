from pathlib import Path
import re

root = Path("🧰️framework/🛍️products/💻️os")
old = "semio_framework_value_native_decoding_retirement"
new = "semio_framework_value_native_decoding"
symbols = {"NativeDecodeCloseControl", "NativeDecodeContinuationWithRetirement", "NativeDecodePauseWithRetirement", "NativeDecodeWithRetirement", "NativeDetachedRetirementDecodeContinuation", "NativeRetirementDecodeControl", "NativeDecodeFrame"}
changes = []
for path in root.rglob("*.rs"):
    text = path.read_text()
    if old not in text:
        continue
    occurrences = re.findall(re.escape(old) + r"::(?:\{([^}]+)\}|([A-Za-z_][A-Za-z_0-9]*))", text)
    names = {name.strip().split(" as ")[0] for group, single in occurrences for name in (group.split(",") if group else [single])}
    if not occurrences or names - symbols or old + "::NativePreparedDecodeControl" in text:
        raise RuntimeError(f"unreviewed decoder contract import: {path}: {names}")
    current = path.read_text()
    if current != text:
        raise RuntimeError(f"concurrent source update: {path}")
    path.write_text(text.replace(old + "::", new + "::"))
    changes.append(f"- Source `{path}`: {', '.join(sorted(names))}")

old_dep = "semio-framework-value-native-decoding-retirement"
new_dep = "semio-framework-value-native-decoding"
for path in root.rglob("Cargo.toml"):
    text = path.read_text()
    if old_dep not in text:
        continue
    package = re.search(r'(?m)^name\s*=\s*"([^"]+)"', text)
    lines = text.splitlines(keepends=True)
    found = []
    section = ""
    for line in lines:
        match = re.match(r"^\[([^]]+)\]", line)
        if match:
            section = match.group(1)
        if re.match(r"^" + old_dep + r"\s*=", line):
            if section not in ("dependencies", "dev-dependencies", "build-dependencies") or "/♻️retirement/" not in line:
                raise RuntimeError(f"unreviewed manifest edge: {path}: {line}")
            found.append(section)
    if not package or len(found) != 1 or re.search(r"(?m)^" + new_dep + r"\s*=", text):
        raise RuntimeError(f"unreviewed package or existing decoder edge: {path}")
    updated = text.replace(old_dep + " =", new_dep + " =").replace("/♻️retirement/📦️packages/🦀️rust", "/📦️packages/🦀️rust")
    if path.read_text() != text:
        raise RuntimeError(f"concurrent manifest update: {path}")
    path.write_text(updated)
    changes.append(f"- Package `{package.group(1)}` `{path}`: {found[0]} retirement → decoder")

report = Path(".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️16/LAYOUT-PLUGIN-END-TO-END/os-decoder-owner-migration.md")
report.write_text("# OS Decoder Owner Migration\n\n" + "\n".join(changes) + "\n")
print(f"Recorded {len(changes)} changes in {report}")
