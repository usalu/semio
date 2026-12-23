"""🚪️ Ports the framework pieces the hub needs (actor id re-export, waiting check, settle observer, original query, child slots) from the live tree into the frozen copy."""
import pathlib, re, shutil, sys

live = pathlib.Path.cwd()
frozen = pathlib.Path.home() / ".rb/rm"
os_modules = "🧰️framework/🛍️products/💻️os/🔨️modules"


def text(root, path):
    return (root / path).read_text()


def edit(path, old, new, count=1):
    value = text(frozen, path)
    if new in value:
        return
    if value.count(old) < 1 or (count and value.count(old) != count):
        sys.exit(f"anchor {old!r} found {value.count(old)} times in {path}")
    (frozen / path).write_text(value.replace(old, new))


host = f"{os_modules}/🔌️plugin/🖥️host/📦️packages/🦀️rust/🦀️.rs"
edit(host, "post_turn_relay::{PluginInstanceHandle, ", "post_turn_relay::{PluginInstanceHandle, RuntimeActorId, ")

authority = "🌎️hub/🗿️artifact-authority/🦀️.rs"
block = re.search(r"\n    /// ⏳️ \[`Self::checkpoint`\] for work that only waits.*?\n    }\n", text(live, authority), re.S).group(0)
if "fn check_wait" not in text(frozen, authority):
    value = text(frozen, authority)
    start = value.index("pub fn checkpoint(&self")
    end = value.index("\n    }\n", start) + len("\n    }\n")
    (frozen / authority).write_text(value[:end] + block + value[end:])

for path in (f"{os_modules}/🔌️plugin/🖥️host/🔔️wake/📃️policy/🦀️.rs", f"{os_modules}/🏪️store/🚪️io/🦀️.rs"):
    shutil.copyfile(live / path, frozen / path)

for path in (f"{os_modules}/🏪️store/📦️codec/🏭️factory/📥️lifted/🏪️store/🦀️.rs", f"{os_modules}/🌉️mcp/🏠️workspace/🗂️guest-document-codec/🦀️.rs"):
    lines = text(frozen, path).split("\n")
    wanted = text(live, path).split("\n")
    for index, line in enumerate(wanted):
        if "original_query:" not in line:
            continue
        if line.strip() == "original_query: None,":
            anchor = wanted[index - 1]
            at = [position for position, candidate in enumerate(lines) if candidate == anchor]
            if len(at) != 1:
                sys.exit(f"anchor {anchor!r} found {len(at)} times in {path}")
            if lines[at[0] + 1] != line:
                lines.insert(at[0] + 1, line)
        else:
            head = line[:60]
            at = [position for position, candidate in enumerate(lines) if candidate.startswith(head)]
            if len(at) != 1:
                sys.exit(f"line {head!r} found {len(at)} times in {path}")
            lines[at[0]] = line
    (frozen / path).write_text("\n".join(lines))

manifest = "🧰️framework/🔨️modules/🛂️manifest/🧾️plugin-manifest/🦀️.rs"
source = text(live, manifest)
struct = re.search(r"\n/// 🧒️ One child slot of one parent document.*?\n}\n", source, re.S).group(0)
field = re.search(r"    /// 🪆️ The owned child slots.*?pub child_slots: Vec<ChildSlotDeclaration>,\n", source, re.S).group(0)
if "pub struct ChildSlotDeclaration" not in text(frozen, manifest):
    value = text(frozen, manifest)
    start = value.index("pub struct PluginManifest {")
    end = value.index("\n}\n", start) + 1
    (frozen / manifest).write_text(value[:end] + field + "}\n" + struct + value[end + 2:])

framework = "🧰️framework/📦️packages/🦀️rust/🦀️.rs"
value = text(frozen, framework)
if "ChildSlotDeclaration" not in value:
    value, changed = re.subn(r"(pub use semio_framework_manifest_plugin::\{)", r"\1ChildSlotDeclaration, ", value)
    print("framework re-exports", changed)
    (frozen / framework).write_text(value)

for path in (f"{os_modules}/🔌️plugin/🏗️builder/🔌️program/🦀️.rs", f"{os_modules}/🔌️plugin/🛂️describe/🦀️.rs", f"{os_modules}/🔌️plugin/⚛️reactor/🏃️runtime/📦️instances/🪪️descriptor/🦀️.rs"):
    lines = text(frozen, path).split("\n")
    if any("child_slots:" in line for line in lines):
        continue
    wanted = text(live, path).split("\n")
    for index, line in enumerate(wanted):
        if "child_slots: Vec::new()," not in line:
            continue
        anchor = wanted[index - 1]
        if "commit_witness_version" in anchor:
            anchor = wanted[index - 2]
        at = [position for position, candidate in enumerate(lines) if candidate == anchor]
        if not at:
            print("unmatched", path, repr(anchor))
        for position in reversed(at):
            if "child_slots:" not in lines[position + 1]:
                lines.insert(position + 1, line)
    (frozen / path).write_text("\n".join(lines))
print("ported")
