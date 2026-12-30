#!/bin/zsh
set -eu
cd "${0:A:h}"
export PREVIEW="$PWD/🗑️generated"
while [[ ! -f Cargo.lock && "$PWD" != / ]]; do cd ..; done
[[ -f Cargo.lock ]]
export SEMIO_LANGUAGE=en SEMIO_DASHBOARD_VIEW=work
printf '\033]0;Semio · Worker activity\007'
exec "$PREVIEW/target/debug/semio" tui
