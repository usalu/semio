# Usage: check.sh <log> <cargo subcommand and flags…>  over the six norm plugins, through repo cargo
log="$1"; shift; cd /Users/ueli/Documents/semio
P=""; for x in ${PLUGINS:-energy product-data eurocode eurocode-ground eurocode-structural eurocode-materials}; do P="$P -p semio-hub-norm-$x${SUFFIX:-}"; done
sub="$1"; shift
repo cargo --store=shared --configuration=prototype -- "$sub" --manifest-path 🌎️hub/Cargo.toml $P "$@" > "$log" 2>&1; echo "exit $?" >> "$log"
