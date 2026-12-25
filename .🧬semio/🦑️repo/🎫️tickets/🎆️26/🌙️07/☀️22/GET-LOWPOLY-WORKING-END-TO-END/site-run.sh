#!/bin/zsh
# 🚚️ Prepares, bundles and publishes the static site under a memory grant; no Cargo may run at the same time. Usage: site-run.sh [<destination>]   Env: GRANT_MB=2816
here=${0:A:h}; cd "${here%%/.🧬semio/*}" || exit 2
SEMIO_LANGUAGE=en repo capacity run --memory=${GRANT_MB:-2816} -- zsh "$here/site-inner.sh" "$@" 2>&1 | grep -vE '^\[capacity\]|^Waiting|^Run|^Read|kB' | cut -c1-900 | tail -40
