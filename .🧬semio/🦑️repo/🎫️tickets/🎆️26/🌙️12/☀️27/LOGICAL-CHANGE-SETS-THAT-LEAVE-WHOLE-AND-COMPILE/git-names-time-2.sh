#!/bin/sh
# usage: git2.sh ; second half of git-names-time.sh: bigger delta cache, one pack without file contents. Works only in the copy.
W=$HOME/.local/share/semio/git-measure; G=$W/copy.git; N=$W/names.git; export GIT_OPTIONAL_LOCKS=0 GIT_CONFIG_NOSYSTEM=1
tip=$(git --git-dir="$G" rev-parse HEAD); echo "commits $(git --git-dir="$G" rev-list --count HEAD), packs $(ls "$G"/objects/pack/*.pack | wc -l)"
ask(){ d=$2; c=$3; for n in 1 2; do l=$(sysctl -n vm.loadavg | awk '{print $2}'); /usr/bin/time -l sh -c "git --git-dir='$d' --no-optional-locks -c core.fsmonitor=false -c core.quotepath=false $c log --format= --name-only --no-renames --no-color -z $tip | tr -cd '\\000' | wc -c" > "$W/t2" 2>&1; echo "$1 | run $n | names $(head -1 "$W/t2" | tr -d ' ') | $(grep real "$W/t2") | load $l"; done; }
ask "as it is, delta cache 1g" "$G" "-c core.deltaBaseCacheLimit=1g"
[ "$(df -g "$W" | tail -1 | awk '{print $4}')" -gt 35 ] || { echo "disk too short for the pack"; exit 8; }
[ -d "$N" ] || { echo "one pack $(date +%T)"; git -c core.fsmonitor=false clone -q --bare --no-local --filter=blob:none "file://$G" "$N.new" 2>&1 | tail -2; mv "$N.new" "$N"; du -sh "$N"; date +%T; }
ask "one pack" "$N" ""
git --git-dir="$N" commit-graph write --reachable --changed-paths 2>&1 | tail -1
ask "one pack and graph" "$N" ""
ask "one pack, graph, delta cache 1g" "$N" "-c core.deltaBaseCacheLimit=1g"
