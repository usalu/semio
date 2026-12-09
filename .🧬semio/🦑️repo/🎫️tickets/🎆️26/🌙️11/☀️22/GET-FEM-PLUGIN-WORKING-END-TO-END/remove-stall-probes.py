"""🧹️ Removes the ungated `[stallprobe]` and `[PROBE4]` eprintln probes left from the 2026-12-07 command-stall investigation (receiving-admission-fix-2026-12-08.md).

Usage: python -I remove-stall-probes.py <repo root>
"""
import os
import re
import sys

sys.stdout.reconfigure(encoding="utf-8")
root = sys.argv[1]
modules = os.path.join(root, "🧰️framework", "🛍️products", "💻️os", "🔨️modules")
paths = [os.path.join(modules, "🏪️store", "⚙️engine", "🧳️bundle", "🦀️.rs"), os.path.join(modules, "🔌️plugin", "🧵️instance", "🧾️typed-operations", "📥️staging", "📬️publication", "🏃️mounted-run-and-pump", "🦀️.rs"), os.path.join(modules, "🏪️store", "📬️paged-one-item", "🧬️mutation-apply", "🦀️.rs")]
for path in paths:
    text = open(path, encoding="utf8", newline="").read()
    lines = [line for line in text.splitlines(keepends=True) if not (line.lstrip().startswith("{thread_local!") and "[stallprobe]" in line)]
    text = "".join(lines)
    text = re.sub(r"let reported=receiving\.with_effect_reported\(grant,quote,run\)\?;if reported\.is_none\(\)\{[^\n]*\[PROBE4 once-none\][^\n]*\}\}\n", "let reported=receiving.with_effect_reported(grant,quote,run)?;\n", text)
    text = re.sub(r"  let entered=self\.stage;let outcome=(self\.advance_impl\(before,mutation,post,body,grant,receiving\));[^\n]*\[PROBE4 idle\][^\n]*\n  outcome\n", r"  \1\n", text)
    open(path + ".probe.tmp", "w", encoding="utf8", newline="").write(text)
    os.replace(path + ".probe.tmp", path)
    print(path.rsplit("modules", 1)[1], "stallprobe" in text, "PROBE4" in text)
