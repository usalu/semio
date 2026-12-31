#!/bin/zsh
# usage: repo capacity run --memory=1024 -- zsh base-trial.sh <native program> <new scratch folder> --expect=today|repaired [--preflight-only]
# TRIAL=rounds-trial.py runs that trial in the same sandbox. The sandbox of spread.sh (writes only below the scratch folder, no launchctl, signals only inside it) plus no IP network; base-trial.py proves it before the first start.
set -u; (( $# >= 3 )) || { sed -n 2p $0; exit 2; }
BINARY=${1:A} S=${2:A} T=${0:A:h}; shift 2
[[ $S == /Users/Shared/* || $S == /Users/*/Documents/* || $S == /Users/*/Library/* || -e $S ]] && { echo "refused: the scratch folder must be a new folder away from the store, the repository and Library"; exit 2; }
mkdir -p "$S"
exec nice -n 10 sandbox-exec -p "(version 1)(allow default)(deny file-write*)(allow file-write* (subpath \"$S\") (literal \"/dev/null\") (literal \"/dev/tty\") (subpath \"/dev/fd\"))(deny process-exec (literal \"/bin/launchctl\"))(deny signal)(allow signal (target same-sandbox))(deny network* (remote ip))(deny network* (local ip))" python3 -I -u "$T/${TRIAL:-base-trial.py}" "$BINARY" "$S" "$@"
