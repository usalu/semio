"""🧮️ Splits the missing modules by what the procedural playground needs: Rust for the components, TypeScript for the served shell; modules of other plugins do not count.

Usage: python3 missing-for-us.py <output of source-completeness.py>
"""
import re, sys

ours = re.compile(r"🔌️plugins/(🌀️procedural|🌊️flow|📖️playbook|🗄️stdio)/")
tolerated = re.compile(r"📄️paged-result|🧩️extension-create")
rust, shell, other = [], [], []
for line in open(sys.argv[1], encoding="utf8"):
    if " -> " not in line:
        continue
    source = line.split(" -> ")[0]
    if tolerated.search(line) or "🔌️plugins/" in source and not ours.search(source):
        other.append(line)
    elif re.search(r"\.rs$", source):
        rust.append(line)
    else:
        shell.append(line)
print(f"components {len(rust)}, shell {len(shell)}, not needed {len(other)}")
for line in rust:
    print("  rust", line.strip()[-150:])
