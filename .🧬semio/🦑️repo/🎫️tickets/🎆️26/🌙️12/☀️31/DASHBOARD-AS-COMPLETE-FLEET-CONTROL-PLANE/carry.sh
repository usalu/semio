#!/bin/sh
# 🚚️ The way of a Rust stage of this ticket to a worker. Usage: sh carry.sh <window|screens|contracts|board|waiting> prepare | check <worker> <digest> | test <worker> <digest> | upload-line
# screens: the two small crates of the window whose first run prints the expected screens; it uses the source folder and digest of window and is never prepared by itself. prepare: completes the root lock by links and lays the source folder anew (no slot, no compiler, only above 28 GiB). check, test, upload-line: print the exact command and start nothing; remote-exec names the turn and starts the job through its runner.
D="$(cd "$(dirname "$0")" && pwd)"; cd "${D%/.🧬semio/*}" || exit 9; H="$HOME/.local/share/semio"; M="🧰️framework/🛍️products/🦑️repo/🔨️modules"; P=semio-framework-repo-dashboard
case "$1" in
window) N=fleet-window-reads-the-records; W="$M/🎛️dashboard"; C="$P-fleet-facts,$P-wire,$P-daemon,$P-daemon-laws,$P-labels,$P-preferences,$P-registry,$P-terminal-fleet-view,$P-terminal-core,$P-terminal,$P-terminal-laws,$P";;
screens) N=fleet-window-reads-the-records; W="$M/🎛️dashboard"; C="$P-fleet-facts,$P-terminal-fleet-view";;
contracts) N=agent-runtime-neutral-contracts; W="$M/🕹️agent-runtime"; C=semio-framework-repo-agent-runtime;;
board) N=board-in-small-files; W="$M/🚧️blockers"; C=semio-framework-repo-events,semio-framework-repo-blockers;;
waiting) N=waiting-decisions-compile; W="$M/🎛️dashboard"; C="$P-waiting-decisions";;
*) echo "window | screens | contracts | board | waiting"; exit 2;;
esac
line() { t=""; [ "$1" = check ] && t=" --tests"; echo "SEMIO_FLEET_RUN_FALLBACK=off SEMIO_REPO_SELF_REINSTALL=off repo --language=en fleet run --on $2 cargo carried --platform=darwin-arm64 --source=$3 --action=$1 --configuration=prototype --parallelism=1$t --packages=$C --output=$H/$N-out ."; }
case "$2" in
prepare)
  [ "$1" = screens ] && { echo "prepare window"; exit 2; }
  python3 -I "$D/bases-fit.py" "$H/$N-stage" || exit 3
  [ "$(df -g /System/Volumes/Data | awk 'NR==2{print $4}')" -ge 28 ] || { echo "below 28 GiB, not started"; exit 4; }
  A="$(date +%H%M%S)"; if [ "$1" != board ]; then L="$H/$N-links-$A"; mkdir -p "$L" || exit 9; T="$HOME/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin"
  CARGO="$T/cargo" RUSTC="$T/rustc" python3 -I "$D/lock-by-links.py" "$H/$N-stage" "$L" "$HOME/.cargo/registry/index" || exit 1; fi
  [ -e "$H/$N-folder" ] && { mv "$H/$N-folder" "$H/$N-folder-old-$A" || exit 9; }
  nice -n 19 python3 -I "$D/../LIVE-IS-WHOLE/crate-folder-in-order.py" . "$C" "$H/$N-folder" "--stage=$N-stage" --tests "--with=$W" || exit 1
  (cd "$H/$N-stage/tree" && find . -type f) | while IFS= read -r f; do cmp -s "$H/$N-stage/tree/$f" "$H/$N-folder/$f" || echo "NOT IN THE FOLDER: $f"; done;;
check|test) line "$2" "${3:?worker}" "${4:?digest}";;
upload-line) line check g1-m17 "$H/$N-folder";;
*) echo "prepare | check | test | upload-line"; exit 2;;
esac
