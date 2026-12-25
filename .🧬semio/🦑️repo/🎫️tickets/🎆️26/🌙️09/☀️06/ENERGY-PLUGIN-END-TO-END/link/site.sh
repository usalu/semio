# 🚢️ Bundles and exports the energy site: site.sh <export folder>
cd /Users/ueli/Documents/semio
BUN=/Users/ueli/Library/Caches/semio/runtimes/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f/bun
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️06/ENERGY-PLUGIN-END-TO-END"
repo capacity run --memory=1800 -- "$BUN" "$T/site/bundle.mjs" /Users/ueli/.frz/energy-site/src /Users/ueli/.frz/energy-site/dist > "$T/🗑️generated/bundle.log" 2>&1 || { grep -aiE 'error' "$T/🗑️generated/bundle.log" | head -8 | cut -c1-500; exit 1; }
SEMIO_SITE_SOURCE=/Users/ueli/.frz/energy-site/src repo capacity run --memory=1024 -- "$BUN" "🏢️semio-tech/🎡️play/🔨️modules/🌐️static-site/📜️script.ts" export energy "$1" --from /Users/ueli/.frz/energy-site/dist --descriptor /Users/ueli/.frz/energy-component-energy1 2>&1 | grep -av '^.capacity\|^Waiting\|^Run ' | tail -4 | cut -c1-400
sed -i '' "s#/Users/ueli/.frz/energy-export-[0-9a-z]*#$1#" .claude/launch.json
date +%T
