#!/usr/bin/env bash
set -euo pipefail

here=$(cd "$(dirname "$0")" && pwd)
mode=${1:-plan}
origin=g1-m19
group=g1
account=ueli
provision="$here/kit/topology/🥾️provision/🐚️.sh"
package="$here/brew-download/Homebrew.pkg"
digest=2da4a1ab742b699ae0fc7e4861736dce835cf119702965c67281bd114f31cf53

[ "$(id -u)" = 0 ] || { echo "run with sudo" >&2; exit 2; }
case "$mode" in plan | run) ;; *) echo "usage: worker-setup.sh plan|run" >&2; exit 2 ;; esac

if [ ! -x /opt/homebrew/bin/brew ]; then
  echo "$digest  $package" | shasum -a 256 -c -
  installer -pkg "$package" -target /
fi
export PATH="/opt/homebrew/bin:$PATH"

arguments=("$group" "$origin" --user "$account")
[ "$mode" = plan ] && arguments+=(--plan)
status=0
bash "$provision" "${arguments[@]}" 2>&1 | tee "$here/provision-$mode.log" || status=${PIPESTATUS[0]}
echo "worker-setup $mode finished with exit code $status" | tee -a "$here/provision-$mode.log"
exit "$status"
