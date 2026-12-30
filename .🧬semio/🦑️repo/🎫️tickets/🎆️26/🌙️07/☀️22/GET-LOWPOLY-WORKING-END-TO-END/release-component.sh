#!/bin/zsh
# 🧩️ Copies the edited Rust folders from the live tree into the release stage, builds the component and stores it when it compiled. Usage: release-component.sh <name>   Result: ~/.lp/components/<name>/semio_hub_lowpoly_component.wasm
here=${0:A:h}; live=${here%%/.🧬semio/*}; stage=$HOME/.lp/stage; cd "$live" || exit 2
touch "$HOME/.lp/hold"; trap 'rm -f "$HOME/.lp/hold"' EXIT
for folder in '✏️s/🔌️plugins/💠️lowpoly' '🧰️framework/🔨️modules/🧊️3d/🥽️mesh' '✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🗽️obj' '🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🌍️world/🧩️components/🫧️face-overlay-and-fit'; do
  /usr/bin/rsync -a --checksum --exclude node_modules --exclude target --exclude .cache --exclude Cargo.lock --exclude '*.ts' --exclude '*.tsx' "$folder/" "$stage/$folder/" || exit 3
done
zsh "$here/stage-wasm.sh" "$1" || exit 4
mkdir -p "$HOME/.lp/components/$1" && cp -c "$HOME/.lp/target/wasm32-wasip2/debug/semio_hub_lowpoly_component.wasm" "$HOME/.lp/components/$1/" && echo "stored $1"
