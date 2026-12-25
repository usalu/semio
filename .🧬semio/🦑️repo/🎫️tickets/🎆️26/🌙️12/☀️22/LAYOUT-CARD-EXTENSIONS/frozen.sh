#!/bin/sh
# 🧊️ Lays this ticket's own sources over the frozen source copy ~/.lfz and lists what changed. Everything else keeps the state that built through on 24 December 22:38.
F="$HOME/.lfz"; cd "$(dirname "$0")/../../../../../../.." || exit 1
for p in '✏️s/🔌️plugins/📏️layout' '✏️s/🧑‍💻dev/🎭️variants/📏️layout' '🌎️hub/🧩️compositions/📏️layout' "$@"; do rsync -ac --delete --itemize-changes --exclude node_modules --exclude target --exclude '🗑️generated' --exclude '🤖️generated' --exclude '.DS_Store' "$p/" "$F/$p/" | grep -E '^[>*]' | cut -c1-170; done
# 🛟️ Files another machine keeps resetting: our version lives in ~/.lfb/own and is put back here and in the tree.
[ ! -d "$HOME/.lfb/own" ] || { rsync -rc "$HOME/.lfb/own/" ./; rsync -rc "$HOME/.lfb/own/" "$F/"; }
# 🚧️ Changes of other workers inside our folders that need newer framework parts keep the frozen state.
S="$HOME/.lfb/a776de0a3ffc"; for p in '✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🔨️modules/🏠️host/🧰️owned/🦀️.rs' '✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/⚙️engine/📤️export/📦️packages/🦀️rust/Cargo.toml'; do K="$F/.kept/$(echo "$p" | md5)"; [ -f "$K" ] || { mkdir -p "$F/.kept"; cp "$S/$p" "$K"; }; cp "$K" "$F/$p"; done

# 🧷️ Our fixes to shared framework files, listed one folder or file per line.
while read -r p; do [ -n "$p" ] || continue; if [ -d "$p" ]; then rsync -ac --itemize-changes --exclude node_modules "$p/" "$F/$p/"; else mkdir -p "$F/$(dirname "$p")"; rsync -ac --itemize-changes "$p" "$F/$p"; fi | grep -E '^[>*]' | cut -c1-170; done < "$(ls -d .🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️22/LAYOUT-CARD-EXTENSIONS)/frozen-shared.txt"
sed -i '' 's/^        includeNoExample$/        includeNoExample={activeExampleId !== ""}/' "$F/🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🔎️command-bar/🔶️scope/🟦️.tsx"
# 🪡️ A shared file where another worker's newer signature sits beside our change: the copy keeps the older signature.
python3 -I - "$F/🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/⚙️engine/📥️lifted/🏪️store/↩️supersede-undo-redo-and-backbone-pump/🦀️.rs" <<'P'
import sys
p=sys.argv[1];s=open(p).read();n=s.replace("commit_baseline_checkpoint(&mut self, message: Option<String>, authors: Vec<Author>, identity:","commit_baseline_checkpoint(&mut self, identity:").replace("baseline_checkpoint_transition(message, authors, identity)","baseline_checkpoint_transition(identity)")
if n!=s: open(p,"w").write(n)
P
python3 -I "$(ls -d .🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️22/LAYOUT-CARD-EXTENSIONS)/frozen-guard.py" . "$F"
