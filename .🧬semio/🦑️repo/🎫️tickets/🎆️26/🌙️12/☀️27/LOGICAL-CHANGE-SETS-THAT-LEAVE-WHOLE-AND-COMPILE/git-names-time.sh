#!/bin/sh
# usage: git-names-time.sh <label> ; how long git needs for the question the installed sync asks for every new file (names of the whole history), in a block-sharing COPY of .git that is made here and never in the shared one. Variants: as it is; commit graph; commit graph with changed paths; one pack without file contents (this question reads only commits and trees, and a full repack would need 19 GB). Wall, user and system seconds, first and second run; the machine's load beside each.
R=/Users/ueli/Documents/semio; W=$HOME/.local/share/semio/git-measure; G=$W/copy.git; mkdir -p "$W" || exit 9; export GIT_OPTIONAL_LOCKS=0 GIT_CONFIG_NOSYSTEM=1
[ "$(df -g "$W" | tail -1 | awk '{print $4}')" -gt 35 ] || { echo "disk too short"; exit 8; }
[ -d "$G" ] || { echo "copy $(date +%T)"; /bin/cp -cR "$R/.git" "$G.new" && mv "$G.new" "$G"; rm -f "$G"/index.lock; echo "copied $(date +%T)"; }
case "$G" in "$R"/*) echo "never in the checkout"; exit 9;; esac
tip=$(git --git-dir="$G" rev-parse HEAD); echo "tip $tip, commits $(git --git-dir="$G" rev-list --count HEAD), git $(git --version)"
ask(){ for n in 1 2; do l=$(sysctl -n vm.loadavg | awk '{print $2}'); /usr/bin/time -p sh -c "git --git-dir='$2' --no-optional-locks -c core.fsmonitor=false -c core.quotepath=false log --format= --name-only --no-renames --no-color -z $tip | tr -cd '\\000' | wc -c" > "$W/t" 2>&1; echo "$LABEL | $1 | run $n | names $(head -1 "$W/t" | tr -d ' ') | $(tail -3 "$W/t" | tr '\n' ' ') | load $l"; done; }
LABEL=$1
ask "as it is" "$G"
[ -f "$W/graph-done" ] || { git --git-dir="$G" -c core.fsmonitor=false commit-graph write --reachable 2>&1 | tail -1; touch "$W/graph-done"; }; ask "commit graph" "$G"
[ -f "$W/paths-done" ] || { git --git-dir="$G" -c core.fsmonitor=false commit-graph write --reachable --changed-paths 2>&1 | tail -1; touch "$W/paths-done"; }; ask "commit graph with changed paths" "$G"
N=$W/names.git; [ -d "$N" ] || { echo "one pack $(date +%T)"; git -c core.fsmonitor=false clone -q --bare --no-local --filter=blob:none "file://$G" "$N.new" 2>&1 | tail -2; mv "$N.new" "$N"; du -sh "$N"; }
ask "one pack, commits and trees only" "$N"
[ -f "$W/npaths-done" ] || { git --git-dir="$N" commit-graph write --reachable --changed-paths 2>&1 | tail -1; touch "$W/npaths-done"; }; ask "one pack and commit graph" "$N"
