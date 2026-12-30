# ⏱️ Runs the trial seal alone, pauses below 12.5 GiB of free disk, stops above 3 GB of its own memory, and keeps the time and the memory peak of every phase: sh seal.sh <build round>
S=/private/tmp/claude-501/s/978791244349/scratchpad
exe=${EXE:-$S/repo-cli-tests}
if [ -n "${1:-}" ]; then python3 -I - "$S/logs/$1.log.json" "$exe" <<'P' || exit 2
import json,shutil,sys
rows=[json.loads(l) for l in open(sys.argv[1]) if l.startswith("{")]
found=[r["executable"] for r in rows if r.get("executable") and r["target"]["name"]=="semio_framework_repo_cli"]
shutil.copy2(found[-1],sys.argv[2])
P
fi
cd "$S/tree/🧰️framework/🛍️products/🦑️repo/🔨️modules/⌨️cli/📦️packages/🦀️rust" || exit 2
export HOME=$S/build-home SEMIO_TRIAL_SEAL=$S/trial-seal SEMIO_REPO_SELF_REINSTALL=off SEMIO_REPO_DOWNLOADS=off RUSTUP_AUTO_INSTALL=0 GOTOOLCHAIN=local GIT_CEILING_DIRECTORIES=$S CARGO_MANIFEST_DIR="$PWD"
O=$S/logs/seal.out; G=$S/trial-seal/g/native
/usr/bin/time -l "$exe" --ignored --nocapture --test-threads=1 seals_this_tree_beside_it > $O 2>&1 &
top=$!; peak=0; held=0; begun=$(date +%s); phase=start; high=0; since=$begun
rm -f $S/logs/seal.stop $S/logs/seal.pauses $S/logs/seal.phases
close() { echo "$phase: $(( $(date +%s) - since )) s, peak $((high / 1024)) MiB, last $((rss / 1024)) MiB" >> $S/logs/seal.phases; }
stop() { echo "stopped in $phase: $*" > $S/logs/seal.stop; kill -TERM ${pid:-$top}; }
while kill -0 $top 2>/dev/null; do
  pid=$(pgrep -P $top | head -1); now=$(ps -o rss= -p ${pid:-$top} | tr -d ' '); [ -z "$now" ] || rss=$now
  line=$(tail -1 $O)
  case $line in
    *Discovering*) next=discover ;; "Reading manifests"*) next=read ;; "Scanning sources"*) next=scan ;; "Putting targets"*) next=assemble ;;
    "Sealing generation"*) next=documents; [ ! -e $G/generations/lock ] || next=write; [ -z "$(ls $G/generations/m 2>/dev/null)" ] || next=read-back; [ ! -e $G/generations/current.json ] || next=publish ;;
    "sealed "*|"assembly "*|"show "*) next=queries ;; *) next=$phase ;;
  esac
  if [ "$next" != "$phase" ]; then close; phase=$next; high=0; since=$(date +%s); fi
  [ ${rss:-0} -le $high ] || high=$rss; [ ${rss:-0} -le $peak ] || peak=$rss
  free=$(df -k /System/Volumes/Data | awk 'END{print $4}')
  if [ ${rss:-0} -gt 3000000 ]; then stop "$rss KB of memory"; break; fi
  if [ $free -lt 13107200 ] && [ -n "$pid" ]; then
    kill -STOP $pid; from=$(date +%s); echo "paused $(date +%T) at $free KB free" >> $S/logs/seal.pauses
    while [ $free -lt 13369344 ] && [ $(( $(date +%s) - from )) -lt 2400 ]; do sleep 3; free=$(df -k /System/Volumes/Data | awk 'END{print $4}'); done
    kill -CONT $pid; held=$(( held + $(date +%s) - from )); echo "resumed $(date +%T) at $free KB free" >> $S/logs/seal.pauses
    [ $free -ge 13107200 ] || { stop "$free KB free"; break; }
  fi
  [ $(( $(date +%s) - begun )) -lt ${LIMIT:-1500} ] || { stop "time"; break; }
  sleep ${EVERY:-0.5}
done
close
wait $top; echo "exit $? peak-seen $peak KB, paused $held s $(cat $S/logs/seal.stop 2>/dev/null)" >> $O
