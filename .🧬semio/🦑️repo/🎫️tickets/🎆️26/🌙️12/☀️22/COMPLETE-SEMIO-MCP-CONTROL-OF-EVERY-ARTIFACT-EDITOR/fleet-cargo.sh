#!/bin/bash
# 🛰️ Cargo on the build copy with its rustc units compiled by fleet workers (`repo cargo` + SEMIO_OFFLOAD): sh fleet-cargo.sh <cargo arguments>
# Same arguments as native-cargo.sh. FLEET_OFFLOAD=pin:<origin>|distribute|never (default: pin the free worker with the most free disk, else distribute), FLEET_PARALLELISM=<cores> (default 4). Cargo, the unit cache, build scripts and test binaries run here, so a memory grant of about 1.5 GB on this host is still held for the whole run: see report-fleet.md before using it beside native-cargo.sh builds.
[ -n "$FLEET_CARGO_BASH" ] || FLEET_CARGO_BASH=1 exec /bin/bash "$0" "$@"
unset FLEET_CARGO_BASH
cd /Users/ueli/Documents/semio || exit 1
copy="$PWD/.cache/native-mcp/src"
verb="$1"; [ -n "$verb" ] || { echo "usage: sh fleet-cargo.sh <check|test|build|clippy> [cargo arguments]" >&2; exit 2; }; shift
args=(); manifest="$copy/Cargo.toml"
while [ $# -gt 0 ]; do
  case "$1" in
    --) break;;
    --offline) shift;;
    --jobs|-j) shift 2;;
    --jobs=*) shift;;
    --manifest-path) case "$2" in /*) manifest="$2";; *) manifest="$copy/$2";; esac; shift 2;;
    --manifest-path=*) value="${1#*=}"; case "$value" in /*) manifest="$value";; *) manifest="$copy/$value";; esac; shift;;
    *) args+=("$1"); shift;;
  esac
done
offload="$FLEET_OFFLOAD"
if [ -z "$offload" ]; then
  own="$(python3 -c 'import json;print(json.load(open(".cache/f/machine.json"))["origin"])' 2>/dev/null)"
  worker="$(repo fleet status --section=hosts --language=en | awk -v own="$own" '$2 == "free" && $1 != own { if ($9 + 0 > disk) { disk = $9 + 0; name = $1 } } END { print name }')"
  offload="${worker:+pin:$worker}"
fi
export SEMIO_OFFLOAD="${offload:-distribute}" SEMIO_LANGUAGE=en CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0
export SEMIO_TEST_ARTIFACT_DIR="${SEMIO_TEST_ARTIFACT_DIR:-$PWD/.cache/native-mcp/test-artifacts}"; mkdir -p "$SEMIO_TEST_ARTIFACT_DIR"
export SEMIO_PLUGIN_CATALOG="${SEMIO_PLUGIN_CATALOG:-$copy/✏️s/🧑‍💻dev/🧩️catalog/🤖️generated}"
exec repo cargo --store=shared --configuration=prototype --parallelism="${FLEET_PARALLELISM:-4}" -- "$verb" --manifest-path "$manifest" "${args[@]}" "$@"
