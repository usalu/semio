#!/bin/sh
# 🌐️ Turns the compiled components into the finished site: descriptors, catalogue, the ten component passes, bundle, pages, export, and the copy into the Pages checkout; a finished stage is kept: release-site.sh [target folder]
here=$(cd "$(dirname "$0")" && pwd -P); L="$here/🗑️generated/site"; APP=${APP:-/private/tmp/claude-501/flowapp}; target=${1:-$HOME/Documents/flow.semio-tech.com}
x="✏️s/🔌️plugins/🌊️flow/🧩️extensions"; play="🏢️semio-tech/🎡️play"; stages="🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🏗️build/🧩️driver-stages"
names="flow flow-extension-list flow-extension-logic flow-extension-math flow-extension-primitive flow-extension-text flow-extension-dictionary flow-extension-draw flow-extension-bim flow-extension-brep"
run(){ n=$1; case "$(tail -1 "$L/$n.log" 2>/dev/null)" in "EXIT 0 "*) echo "$n kept"; return 0;; esac
 for round in 1 2 3 4 5 6; do sh "$here/copy-stage.sh" "$@"; code=$?; [ $code = 75 ] || break; sleep 20; done; echo "$n exit $code $(date '+%H:%M:%S')"; [ $code = 0 ] || exit $code; }
run site-describe . "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🚀️release/📜️script.ts" components describe $names --profile release
run site-catalogue "✏️s/🧑‍💻dev" ./🧩️catalog/📣️publication/📜️script.ts generate
run site-pass-flow . "$stages/📜️script.ts" pass --workspace 🌎️hub/Cargo.toml --component flow
for d in "$APP/$x"/*/; do n=$(basename "$d" | sed 's/^[^a-z]*//'); [ -f "$d/Cargo.toml" ] && run "site-pass-$n" . "$stages/📜️script.ts" pass --workspace "$x/$(basename "$d")/Cargo.toml" --component "flow-extension-$n"; done
run site-bundle "$play" ./🔨️modules/📦️site/📜️script.ts bundle
run site-pages "$play" ./🔨️modules/📦️site/📜️script.ts pages
run site-export "$play" ./🔨️modules/📦️site/📜️script.ts export
out="$APP/$play/dist/cdn/play"; [ -f "$out/index.html" ] || { echo "no index.html in $out"; exit 1; }
big=$(find "$out" -type f -size +99M); [ -z "$big" ] || { echo "too large for GitHub: $big"; exit 1; }
rsync -a --delete --exclude=.git --exclude=README.md "$out/" "$target/"
echo "published $(find "$target" -path "$target/.git" -prune -o -type f -print | wc -l) files, $(du -sh "$target" | cut -f1)"
