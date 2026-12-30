#!/bin/zsh
# site.sh : strip, describe, transpile, build the site into ~/.frz/site-1228/deploy
set -e
T="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️26/GET-BIM-PLUGIN-WORKING-END-TO-END"
D=$HOME/.frz/bim-component-1228; O="$D/root/🌎️hub/🧩️compositions/🏙️bim/🧩️component"; mkdir -p "$O"
python3 -I "$T/site/strip-names.py" ~/.sbct/t/rel/wasm32-wasip2/release/semio_hub_bim_component.wasm "$D/semio_hub_bim_component.wasm"
~/.frz/site-1228/tools/semio-plugin-describe describe "$D/semio_hub_bim_component.wasm" --out "$O" --prepare-actor > ~/.sbct/describe.log 2>&1 || { tail -5 ~/.sbct/describe.log; exit 1; }
tail -1 ~/.sbct/describe.log | cut -c1-120
cat > ~/.sbct/sitecmd.sh <<X
#!/bin/zsh
export HOME=$HOME PATH="$PATH" DESCRIPTOR_ROOT="$D/root"; cd "$T"; exec sh site/component-1228.sh $HOME/.frz/site-1228/src "$D/semio_hub_bim_component.wasm"
X
chmod +x ~/.sbct/sitecmd.sh; cd /Users/ueli/Documents/semio; SEMIO_LANGUAGE=en repo capacity run --memory=3500 -- ~/.sbct/sitecmd.sh 2>&1 | command grep -E "^\[site\]|REFUSED|rror" | tail -8 | cut -c1-300
