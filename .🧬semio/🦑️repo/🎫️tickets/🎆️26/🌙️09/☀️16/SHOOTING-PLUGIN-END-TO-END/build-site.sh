#!/bin/sh
# 🌐️ Bundles the Shooting playground as a static site without a server and copies it into a checkout. Everything there except .git, README.md and CNAME is replaced. Usage: build-site.sh <target folder> [prototype|release]
T="$(cd "$(dirname "$0")" && pwd)"
cd "$T/../../../../../../.." || exit 1
target="$1"; mode="${2:-prototype}"
[ -d "$target/.git" ] || { echo "$target is not a checkout"; exit 2; }
L="$T/🗑️generated/site-$mode.log"
env -u S_HUB_URL -u S_DATA_DIR S_LOCAL_ONLY=1 repo --language=en run @semio-tech/framework-os-dev:build-shooting-react --configuration="$mode" > "$L" 2>&1 || { echo "build failed, see $L"; grep -aE -A6 "^error|Error:" "$L" | cut -c1-300 | head -40; exit 1; }
out=".cache/b/p/m/vite/$mode/$(printf 'os-dev:shooting:react' | shasum -a 256 | cut -c1-16)/out"
[ -f "$out/index.html" ] || { echo "no index.html in $out"; exit 1; }
rsync -a --delete --exclude=/.git --exclude=/README.md --exclude=/CNAME "$out/" "$target/"
touch "$target/.nojekyll"
printf '3d-to-2d.semio-tech.com\n' > "$target/CNAME"
du -sh "$target"; find "$target" -type f -size +50M -not -path '*/.git/*'
