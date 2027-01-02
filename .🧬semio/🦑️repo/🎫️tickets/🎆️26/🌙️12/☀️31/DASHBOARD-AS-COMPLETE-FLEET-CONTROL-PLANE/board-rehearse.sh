#!/bin/zsh
# 🎭️ One rehearsal of `board-in-small-files-stage` on a copy of the board; the live board is only read. Run through gentle-run.py.
O="${0:A:h}"; cd "${O%%/.🧬semio/*}" || exit 9; M="🧰️framework/🛍️products/🦑️repo/🔨️modules"; B="$M/🚧️blockers"; S="$HOME/.local/share/semio/board-in-small-files-stage/tree"
R="$(mktemp -d)"; trap 'rm -rf "$R"' EXIT; trap 'exit 143' TERM INT
mkdir -p "$R/.git" "$R/.🧬semio/🦑️repo/🚧️blockers"; cp ".🧬semio/🦑️repo/🚧️blockers/"*.jsonl "$R/.🧬semio/🦑️repo/🚧️blockers/" || exit 9
echo "copy of the board: $(du -sm "$R" | cut -f1) MB"
# the staged module needs its neighbours by relative path, so a folder of links stands in for the checkout
T="$R/tree"; mkdir -p "$T/$M"; for d in "$PWD/$M"/*; do [ "${d:t}" = "🚧️blockers" ] || ln -s "$d" "$T/$M/${d:t}"; done
ln -s "$PWD/🧰️framework/🔨️modules" "$T/🧰️framework/🔨️modules"; cp -R "$M/🚧️blockers" "$T/$M/"; cp -R "$S/$B/" "$T/$B/"
SEMIO_REPO_SELF_REINSTALL=off nice -n 19 repo "$O/board-rehearsal.ts" "$R" "$PWD/$B" "$T/$B"
