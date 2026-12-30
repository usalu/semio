"""🧾 Check the live or captured typed effect export and consumption chain."""
import argparse
import pathlib
import re
import sys

FRAMEWORK = pathlib.Path("🧰️framework")
KERNEL = FRAMEWORK / "🔨️modules/🎠️kernel"
PLUGIN = FRAMEWORK / "🛍️products/💻️os/🔨️modules/🔌️plugin"


def check(root):
    """🔗 Report missing links in the authored owned-effect route."""
    symbols = ("HostEffectOwner", "OwnedHostEffect", "host_effect_wire_value", "host_effect_wire_owner")
    checks = [
        (KERNEL / "📮️host-effect/🦀️.rs", tuple(r"\bpub\s+(?:enum|struct|fn)\s+" + name + r"\b" for name in symbols)),
        (KERNEL / "🦀️.rs", (r'#\[path\s*=\s*"📮️host-effect/🦀️\.rs"\]', r"\bmod\s+host_effect\s*;", *(r"pub\s+use\s+host_effect::\{[^}]*\b" + name + r"\b" for name in symbols))),
        (FRAMEWORK / "📦️packages/🦀️rust/🦀️.rs", tuple(r"pub\s+use\s+semio_framework_kernel::\{[^}]*\b" + name + r"\b" for name in symbols)),
        (PLUGIN / "⚛️reactor/🔌️app/🦀️.rs", (r"fn\s+take_owned_typed_operation_effect\([^)]*\)\s*->\s*Option<semio_framework::kernel::OwnedHostEffect>",)),
        (PLUGIN / "🧵️instance/🔌️plugin-app-impl/🦀️.rs", (r"fn\s+take_owned_typed_operation_effect\([^)]*\)\s*->\s*Option<semio_framework::kernel::OwnedHostEffect>\s*\{", r"typed_effect_outbox\.pop\(")),
        (PLUGIN / "⚛️reactor/🏃️runtime/🧰️ops/🧾️typed-operations/🦀️.rs", (r"app\.take_owned_typed_operation_effect\(", r"host_effect_wire_value\(",)),
        (PLUGIN / "⚛️reactor/🔄️turn/📬️task-resumes-and-wire-effects/🦀️.rs", (r"host_effect_wire_owner\(", r"OwnedHostEffect\s*\{",)),
    ]
    missing = []
    for path, patterns in checks:
        try:
            source = (root / path).read_text()
        except OSError:
            missing.append((str(path), "source file"))
            continue
        missing.extend((str(path), pattern) for pattern in patterns if not re.search(pattern, source, re.S))
    return missing


def main():
    """📋 Check one checkout without changing its source."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("root", type=pathlib.Path)
    options = parser.parse_args()
    missing = check(options.root)
    for path, entry in missing:
        print(f"{path}: missing {entry}")
    if not missing:
        print("Owned effect source chain resolves from kernel through facade, queue and wire decoder")
    return int(bool(missing))


if __name__ == "__main__":
    sys.exit(main())
