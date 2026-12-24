"""🔗️ Lists path dependencies whose crate does not exist; exits 1 while there are any, because one of them stops every lock refresh. Test crates are listed only: no other crate depends on them."""
import os, re, sys

bad = []
for root in ("✏️s", "🌎️hub", "🧰️framework"):
    for folder, folders, files in os.walk(root):
        folders[:] = [name for name in folders if name not in ("node_modules", "target", ".cache", "🗑️generated")]
        if "Cargo.toml" in files:
            path = os.path.join(folder, "Cargo.toml")
            for target in re.findall(r'^[^#\n]*\bpath\s*=\s*"([^"]+)"', open(path, errors="ignore").read(), re.M):
                if not target.endswith(".rs") and not os.path.exists(os.path.normpath(os.path.join(folder, target, "Cargo.toml"))):
                    bad.append(f"{path} -> {target}")
print("\n".join(bad))
sys.exit(any("🧪️tests" not in row.split(" -> ")[0] for row in bad))
