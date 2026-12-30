#!/bin/zsh
# usage: repo capacity run --memory=1024 -- perl -e "alarm 900; exec @ARGV" zsh install-hold-trial.sh <new scratch folder>. Sandbox as in change-sets' base-trial.sh: writes only below the scratch folder, no services, no network; only /bin/ps runs outside it (setuid).
set -u; S=${1:A} T=${0:A:h}; [[ $S == /Users/Shared/* || $S == /Users/*/Documents/* || $S == /Users/*/Library/* || -e $S ]] && { echo "refused: a new folder away from store, repository and Library"; exit 2; }
mkdir -p "$S"
exec nice -n 10 sandbox-exec -p "(version 1)(allow default)(deny file-write*)(allow file-write* (subpath \"$S\") (literal \"/dev/null\") (literal \"/dev/tty\") (subpath \"/dev/fd\"))(deny process-exec (literal \"/bin/launchctl\"))(allow process-exec* (with no-sandbox) (literal \"/bin/ps\"))(deny signal)(allow signal (target same-sandbox))(deny network* (remote ip))(deny network* (local ip))" python3 -I -u "$T/install-hold-trial.py" "$S" "${@:2}"
