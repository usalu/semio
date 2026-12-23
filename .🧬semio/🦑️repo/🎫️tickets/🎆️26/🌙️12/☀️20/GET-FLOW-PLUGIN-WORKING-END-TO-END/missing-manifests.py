"""🧩️ Lists path dependencies whose Cargo.toml is not in this checkout (a package split that arrived only in part); exit 1 when there are any."""
import os, re, subprocess, sys

listed = subprocess.run(["git", "ls-files", "-co", "--exclude-standard", "-z", "--", "*Cargo.toml"], capture_output=True).stdout.decode().split("\0")
missing = {}
for manifest in filter(None, listed):
    if "🎫" in manifest or not os.path.exists(manifest):
        continue
    for path in re.findall(r'path\s*=\s*"([^"]*🦀️rust/?)"', open(manifest, encoding="utf-8").read()):
        target = os.path.normpath(os.path.join(os.path.dirname(manifest), path, "Cargo.toml"))
        if not os.path.exists(target):
            missing.setdefault(target, []).append(manifest)
for target, users in missing.items():
    print(target, "<-", users[0])
sys.exit(bool(missing))
