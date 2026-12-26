#!/bin/sh
# 🆕️ Makes a complete build copy of the live tree for plain Cargo: clone, relink, stdio channel, and .cargo/config.toml without the two lines that only let the repository launcher compile. Usage (cwd: repository root): new-copy.sh [<copy, ~/.g/ui by default>]
here="$(cd "$(dirname "$0")" && pwd)"; copy="${1:-$HOME/.g/ui}"
python3 - "$here/clone.py" "$copy" <<'P'
import os, subprocess, sys
skipped = {".git", ".cache", ".nx", ".venv", ".claude", "🗑️generated", ".🧬semio", ".attempts", ".boot-recovery-guards", "test-results"}
subprocess.run(["python3", sys.argv[1], sys.argv[2], *[name for name in sorted(os.listdir(".")) if name not in skipped and not name.startswith("--")]], check=True)
P
python3 -I "$here/relink.py" "$copy" "$HOME/.g/ui" "$HOME/.g/ship" && python3 "$here/stdio-channel.py" "$copy"
sed -i '' -e '/^rustc = ".*🚪️ingress/d' -e '/^rustc-wrapper = "repo"/d' -e '/^target-dir = /d' -e '/^build-dir = /d' "$copy/.cargo/config.toml"
published="$HOME/.g/state/b/p/m/browser/release/modules/🌍️gis"; component="$copy/🌎️hub/🧩️compositions/🌍️gis/🧩️component"
[ ! -d "$published" ] || cp "$published/🔣️.json" "$published/🛂️.descriptor.semio" "$component/"
