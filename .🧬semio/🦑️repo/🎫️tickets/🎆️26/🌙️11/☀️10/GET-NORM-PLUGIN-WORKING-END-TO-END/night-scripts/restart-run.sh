# usage: restart-run.sh <norm> "<queue line>": ends only this norm's outdated run (its shell and everything below it) and marks its queue line as not started
cd /Users/ueli/Documents/semio
tree() { echo "$1"; for c in $(ps axo pid=,ppid= | awk -v p="$1" '$2==p{print $1}'); do tree "$c"; done; }
for root in $(ps axo pid=,command= | grep -E "norm-frozen-build\.sh $1 " | grep -v 'grep\|zsh -c\|restart-run' | awk '{print $1}'); do
  for p in $(tree "$root"); do ps -o command= -p "$p" | grep -qE 'repo capacity run' && kill -TERM "$p" && echo "ended $1: $p"; done
done
sh /private/tmp/claude-501/s/630522798485/scratchpad/requeue.sh "$2"
