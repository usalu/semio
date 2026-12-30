#!/bin/sh
export SEMIO_REPO_SELF_REINSTALL=off
# Red evidence: the new fixture cases against the healer rules live has now (pure functions only, reads only). Arguments: the live healer folder is read, the stage fixture too.
cd /Users/ueli/Documents/semio || exit 2
H="🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🧷️sidecars/🚑️healer"
S="$HOME/.local/share/semio/healer-collect-pause-stage/tree/$H"
BUN=$(command -v bun || echo /Users/ueli/Library/Caches/semio/runtimes/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f/bun)
RULES="$PWD/$H/🟨️.mjs" CASES="$S/🧪️tests/🧫️fixtures/🔣️.json" "$BUN" -e '
const live=await import(process.env.RULES),fixture=JSON.parse(require("node:fs").readFileSync(process.env.CASES,"utf8"));
const bad=fixture.plan.filter(row=>JSON.stringify(live.healPlanV1(row))!==JSON.stringify(row.expected)).map(row=>row.name);
console.log(`${bad.length} of ${fixture.plan.length} plan cases red on the live rules`);for(const name of bad)console.log("  "+name);
console.log(`collect rules on live: healCollectWaitV1 ${typeof live.healCollectWaitV1}, healCollectInRowV1 ${typeof live.healCollectInRowV1}`);process.exit(bad.length?1:0);
'
