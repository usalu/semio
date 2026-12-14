#!/bin/sh
# 🚂️ Lane fable-houses-manga: publishes and proofs the given houses one after the other, each in its own capacity grant (never two at once), log per house in 🗑️generated/manga/chain-<slug>.log.
# Usage: [MEMORY=1000] [LIMIT=980] [EVAL=a,b] sh house-chain.sh <slug> …   (EVAL: houses whose rig facts are refreshed first, inside their own grant)
HERE="$(cd "$(dirname "$0")" && pwd)"
for SLUG in "$@"; do
  case ",$EVAL," in *",$SLUG,"*) REFRESH="$SLUG";; *) REFRESH="";; esac
  EVAL_SLUGS="$REFRESH" CATALOG=1 MOVES=200 sh "$HERE/house-run.sh" "$SLUG" 50,100,200,500 > "$HERE/../🗑️generated/manga/chain-$SLUG.log" 2>&1
done
