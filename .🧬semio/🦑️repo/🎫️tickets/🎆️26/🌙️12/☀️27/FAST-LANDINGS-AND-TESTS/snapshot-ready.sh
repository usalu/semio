# 🚦️ Exit 0 when the supervised snapshot run may start: at least 36200 MiB free (the agreed 35 GiB and a small margin), no hub slot held by remote-cache-exec, every hub command on the text of the stages named after the hub-slot script, the cache server in no handover. Usage: bash snapshot-ready.sh <hub-slot.py> <stage>...
H="$1"; shift; cd "$(dirname "$0")" || exit 9
[ "$(df -m /Users | awk 'NR==2{print $4}')" -ge 36200 ] || exit 1
python3 -I "$H" status | grep -E '^slot' | grep -q '"session": "remote-cache-exec"' && exit 1
for s in "$@"; do case "$(python3 -I tools-taken-over.py "$s" | tail -1)" in *"still old 0") ;; *) exit 1;; esac; done
python3 -I tools-current.py | tail -1 | grep -q "cache server settled" || exit 1
exit 0
