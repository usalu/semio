#!/bin/zsh
export LC_ALL=en_US.UTF-8 SEMIO_REPO_SELF_REINSTALL=off WFC_REPO=$HOME/.cache/semio-wfc/tree2
T="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️19/DEV-WFC-WORKING-FOR-ALL-ARTIFACT-EDITORS"
G="$T/🗑️generated/capabilities"; mkdir -p "$G"
busy() { pgrep -f '^/bin/zsh ./site-release.sh' >/dev/null || pgrep -f '^/bin/zsh .*wfc-cargo.sh' >/dev/null || ps -axo command | grep -qE '^/Users/ueli/.rustup/.*/bin/cargo (test|check) '; }
for pair in "$@"; do
  name=${pair%%:*} art=${pair#*:}
  while busy; do sleep 15; done
  echo "start $name $(date +%T)"
  cd /Users/ueli/Documents/semio && timeout 3000 "$T/wfc-cargo.sh" "$G/$name.log" "$HOME/.cache/semio-wfc/tree2/✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/$art/Cargo.toml" test --workspace --no-fail-fast
  echo "done $name $(date +%T)"
done
