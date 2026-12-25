# 🔁️ rebuild.sh <export folder>: changed crates, link, descriptor, bundle, export
cd /Users/ueli/Documents/semio
W=/Users/ueli/.frz/energy-link
export ENERGY_TOOLS=/Users/ueli/.frz/energy-tools
BUN=/Users/ueli/Library/Caches/semio/runtimes/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f/bun
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️06/ENERGY-PLUGIN-END-TO-END"
quiet() { grep -av '^.capacity\|^Waiting\|^Run \|message_type\|refined\|component-type' "$1" | tail -"$2" | cut -c1-900; }
gate() { m=$1 log=$2; shift 2; for n in $(seq 1 20); do repo capacity run --memory=$m -- "$@" > $log 2>&1 && return 0; grep -aq 'needs at least\|storage' $log || return 1; echo "$(date +%T) refused ($m MB), again"; python3 -I .cache/energy-goal/release.py > /dev/null 2>&1; sleep 10; done; return 1; }
part() { export PART=$1; gate $2 .cache/energy-goal/crates-$1.log /usr/bin/time -l python3 -I $W/crates.py ${CRATES---all} || { quiet .cache/energy-goal/crates-$1.log 40; exit 1; }; quiet .cache/energy-goal/crates-$1.log 34 | grep ' exit '; }
[ -n "$SKIP" ] || echo "$(date +%T) crates"; [ -n "$SKIP" ] || part rest 1536; [ -n "$SKIP" ] || part hub 3600
rm -f $W/linker-new.txt
[ "$SKIP" = link ] || echo "$(date +%T) link"; [ "$SKIP" = link ] || gate 2560 .cache/energy-goal/make.log bash $W/make.sh || { quiet .cache/energy-goal/make.log 12; exit 1; }
quiet .cache/energy-goal/make.log 5
[ -z "$SAMEPAIR" ] || { rm -rf /Users/ueli/.frz/energy-pair; mkdir -p /Users/ueli/.frz/energy-pair; cp /Users/ueli/.frz/energy-component-energy1/*.json /Users/ueli/.frz/energy-component-energy1/*.semio /Users/ueli/.frz/energy-pair/; export ENERGY_PAIR=/Users/ueli/.frz/energy-pair; }
echo "$(date +%T) describe"; gate 1536 .cache/energy-goal/finish.log "$BUN" "$T/site/finish-component.ts" /Users/ueli/.frz/energy-component-raw2/semio_hub_energy_component.wasm /Users/ueli/.frz/energy-component-energy1 || { quiet .cache/energy-goal/finish.log 8; exit 1; }
quiet .cache/energy-goal/finish.log 3
echo "$(date +%T) module"
gate 2110 .cache/energy-goal/module.log sh -c 'cd "$1" && shift && exec "$@"' sh /Users/ueli/.frz/energy-site/src "$BUN" "$PWD/$T/site/module.mjs" /Users/ueli/.frz/energy-site/src /Users/ueli/.frz/energy-component-energy1 /Users/ueli/.l/3f08/c/384936793c20 || { quiet .cache/energy-goal/module.log 12; exit 1; }
staged() {
  python3 -I "$PWD/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️26/GET-BIM-PLUGIN-WORKING-END-TO-END/guest-recovery-1223/materialized.py" /Users/ueli/.frz/energy-site/src && gate 512 .cache/energy-goal/assets.log "$BUN" --smol "$T/site/stage-assets.mjs" /Users/ueli/.frz/energy-site/src && gate 512 .cache/energy-goal/session.log "$BUN" "$T/site/session.mjs" /Users/ueli/.frz/energy-site/src
}
staged > .cache/energy-goal/staged.log 2>&1 || { quiet .cache/energy-goal/staged.log 10; exit 1; }
echo "$(date +%T) site"; bash .cache/energy-goal/site.sh "$1"
