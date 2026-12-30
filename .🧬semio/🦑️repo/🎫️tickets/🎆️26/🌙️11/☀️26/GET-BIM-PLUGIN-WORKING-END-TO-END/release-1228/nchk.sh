#!/bin/zsh
L=$HOME/.sbct/cargo.lock; until mkdir "$L" 2>/dev/null; do p=$(cat "$L/pid" 2>/dev/null); [ -n "$p" ] && ! kill -0 "$p" 2>/dev/null && rm -r "$HOME/.sbct/cargo.lock"; sleep 3; done; echo $$ > "$L/pid"; trap 'rm -r "$HOME/.sbct/cargo.lock"' EXIT
# nchk.sh N : wasm check of the component in ~/.sbct/next; one at a time (lock), waits for its turn
LANE=nextcheck . ~/.sbct/env.sh; SRC=$HOME/.sbct/next; cd $SRC
COMP="$SRC/🌎️hub/🧩️compositions/🏙️bim/🧩️component/📦️packages/🦀️rust/Cargo.toml"
$CARGO check -j ${J:-4} --keep-going --target wasm32-wasip2 --manifest-path "$COMP" -p semio-hub-bim-component > ~/.sbct/ncheck$1.log 2>&1
echo "exit $?"; command grep -aE '^error' ~/.sbct/ncheck$1.log | sort | uniq -c | sort -rn | head -40 | cut -c1-220
