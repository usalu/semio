# 🌳️ One level of a three-level process tree; the level named by the second argument ignores SIGTERM and stays.
if [ "$1" = "$2" ]; then trap ':' TERM; fi
echo $$ >> "$3"
if [ "$1" -lt 3 ]; then sh "$0" $(($1 + 1)) "$2" "$3" & fi
if [ "$1" = "$2" ] || [ "$1" -ge 3 ]; then while :; do sleep 0.05; done; fi
wait
