#!/bin/zsh
# usage: spread.sh <new empty scratch folder>; everything runs in a sandbox that may write only below that folder
S=$1; T=${0:A:h}; N=/Users/Shared/semio-store/v1/native/darwin-aarch64
export OLD=$(ls -d $N/0*fb1d489bee6b1ff4)/repo NEW=$(ls -d $N/0*b39454b64376090b)/repo OLD_DIGEST=e13d499a7060d1da740774c27e1b2a0114eadde899567bc6aecf284eaca4b527 NEW_DIGEST=8c3af72fb2f5f6ef410463117b620f0206767c38b6978132433497c21094fdf6
export NODE=$(command -v node) ENTRY="/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🥾️entry/🟨️.mjs"
exec nice -n 10 sandbox-exec -p "(version 1)(allow default)(deny file-write*)(allow file-write* (subpath \"${S:A}\") (literal \"/dev/null\") (literal \"/dev/tty\") (subpath \"/dev/fd\"))(deny process-exec (literal \"/bin/launchctl\"))(deny signal)(allow signal (target same-sandbox))" python3 -I -u "$T/created-scratch.py" "$OLD" "${S:A}" spread
