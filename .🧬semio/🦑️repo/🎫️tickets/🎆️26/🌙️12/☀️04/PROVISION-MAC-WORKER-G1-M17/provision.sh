#!/usr/bin/env bash
set -euo pipefail

ticket_dir="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
generated="$ticket_dir/🗑️generated"
kit="$generated/kit"
worktree="$HOME/Documents/semio"
store_export="/Users/Shared/semio-store"
store_source="$(mount | awk '$2 == "on" && $3 == "/Volumes/semio-store" { print $1; exit }')"
if [[ "$store_source" != *:"$store_export" ]]; then
  printf '%s\n' "The canonical fleet NFS export must be mounted at /Volumes/semio-store." >&2
  exit 1
fi

case "${1:-}" in
  --plan) log_name=plan-terminal ;;
  '') log_name=provision-terminal ;;
  *) printf 'Usage: %s [--plan]\n' "$0" >&2; exit 2 ;;
esac
[[ "$#" -le 1 ]] || exit 2

cd "$kit"
shasum -a 256 -c SHA256SUMS
cd "$worktree"

export PATH="$HOME/.local/bin:$PATH"
export SEMIO_LANGUAGE=en SEMIO_FLEET_GROUP=g1 SEMIO_FLEET_STORE_ADDRESS="${store_source%:$store_export}"
unset SEMIO_FLEET_NFS_HOST SEMIO_FLEET_NETWORK SEMIO_FLEET_CACHE_ENDPOINT SEMIO_REMOTE_CACHE_ENDPOINT SEMIO_REMOTE_CACHE_TOKEN

set +e
bash "$kit/topology/🥾️provision/🐚️.sh" g1 g1-m17 --user "$(id -un)" "$@" 2>&1 | tee "$generated/$log_name.log"
status=${PIPESTATUS[0]}
printf '%s\n' "$status" > "$generated/$log_name.exit"
exit "$status"
