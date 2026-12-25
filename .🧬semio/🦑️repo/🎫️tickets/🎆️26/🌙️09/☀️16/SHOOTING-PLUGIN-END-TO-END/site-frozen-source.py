"""🧊️ Lets the build copy compile its own frozen sources in release mode. The snapshot it would take lives in ~/.l, which something on this machine empties while the compiler reads it. Only for the copy, never for live. Usage: python3 -I <this file> <copy>; idempotent."""
import os, sys

copy = os.path.abspath(sys.argv[1])
if not os.path.exists(os.path.join(copy, ".site-copy.json")):
    sys.exit("not a build copy")
path = os.path.join(copy, "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🏗️build/🧩️driver-stages/🟦️.ts")
text = open(path, encoding="utf8").read()
old, new = 'if (mode !== "release" && !options.snapshotSources && declared === repoRoot) return run(repoRoot);', 'if (!options.snapshotSources && declared === repoRoot) return run(repoRoot);'
if new not in text:
    if text.count(old) != 1:
        sys.exit("anchor not found")
    os.remove(path)
    open(path, "w", encoding="utf8").write(text.replace(old, new))
print("release builds read the frozen copy")
