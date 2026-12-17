#!/bin/zsh
# 🧪️ Runs the Process two-human witness tests with bun while the repo dependency layer is unavailable: stages the test folder and the terminology source into a scratch tree beside a node_modules symlink to the cached Ajv/fast-json-patch set. Usage: ./process-two-peer-bun.sh [bun test args] | receipts (runs test-process-two-peer.mjs)
T=${0:A:h}; R=${T:h:h:h:h:h:h:h}; S=$T/🗑️generated/mu-bun
P=✏️s/🔌️plugins/🏭️process; E=$P/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🗣️terminology
B=${BUN_BINARY:-$(print -rl $R/.cache/b/t/m/bun/*/bun(N) | head -1)}
NM=$(print -rl $R/.cache/b/d/m/j/*/node_modules(N/) | while read d; do [[ -d $d/ajv && -d $d/fast-json-patch ]] && { print -r -- $d; break; }; done)
[[ -x $B && -n $NM ]] || { echo "bun or node_modules cache missing" >&2; exit 2; }
rm -rf $S && mkdir -p $S/$P/🧪️tests $S/$E && cp -R $R/$P/🧪️tests/👥️two-human $S/$P/🧪️tests/ && cp $R/$E/🦀️.rs $S/$E/ && ln -s $NM $S/node_modules
if [[ $1 == receipts ]]; then
  mkdir -p $S/ticket && cp $T/test-process-two-peer.mjs $T/process-two-peer.json $T/process-two-peer-receipts.json $S/ticket/ && cd $S/ticket && exec $B test-process-two-peer.mjs
fi
cd $S/$P/🧪️tests/👥️two-human && exec $B test "$@"
