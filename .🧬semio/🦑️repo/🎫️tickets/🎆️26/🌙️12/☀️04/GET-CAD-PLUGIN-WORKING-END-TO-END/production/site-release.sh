#!/usr/bin/env bash
# 🚀️ From the finished release component to the published site folder: browser module, catalogue, bundle, checks, copy. Usage: site-release.sh   (the component comes from GUEST_MODE=release boot-live.sh cargo cad)
set -eu -o pipefail
HERE="$(cd "$(dirname "$0")" && pwd)"
export GUEST_MODE=release SEMIO_NATIVE_TRANSPILE_BIN="${SEMIO_NATIVE_TRANSPILE_BIN:-$HOME/.sbc/tools/semio-native-transpile}"
LIVE="${HERE%%/.🧬semio/*}"
export SITE_TREE="${SITE_TREE:-$HOME/.sbc/w}"
python3 -I "$HERE/site-source.py" "$LIVE" "$HOME/.sbc/s" "$SITE_TREE"
BOOT_LIVE_ROOT="$SITE_TREE" SEMIO_LANGUAGE="${SEMIO_LANGUAGE:-en}" "$(find "$LIVE/.cache/b/t/m/bun" -type f -name bun -perm +111 | head -1)" "$HERE/boot-live.ts" support
[ "${SKIP_MODULE:-0}" = 1 ] || bash "$HERE/granted.sh" 3800 3 "$HERE/boot-live.sh" modules cad
grep -q "\"pluginId\": *\"cad\"" "$SITE_TREE/✏️s/🧑‍💻dev/🧩️catalog/🤖️generated/🔌️plugins.json" || { echo "the site tree holds no catalogue with cad"; exit 1; }
"$HERE/publish-site.sh" all
