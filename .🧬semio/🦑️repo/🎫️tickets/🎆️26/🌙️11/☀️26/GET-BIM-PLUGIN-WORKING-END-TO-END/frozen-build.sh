#!/bin/sh
# usage: frozen-build.sh create|update|check|own-store [flags]
#        frozen-build.sh cargo <cargo args...>                  one repo cargo run inside the frozen copy
#        frozen-build.sh fresh <absolute-log-prefix> <args...>  the same through native-build-fresh.sh
here=$(cd "$(dirname "$0")" && pwd)
frozen=${FROZEN:-$HOME/.frz/bim}
verb=${1:?verb}
shift
case $verb in
  create | update | check | own-store) exec python3 -I "$here/frozen-build.py" "$verb" "$@" ;;
  cargo | fresh)
    [ -f "$frozen/.frozen-ready" ] || { echo "no consistent frozen copy at $frozen; run create or update" >&2; exit 1; }
    cd "$frozen" || exit 1
    export SEMIO_SOURCE_SNAPSHOT_MODE=off SEMIO_LANGUAGE="${SEMIO_LANGUAGE:-en}"
    if [ "$verb" = fresh ]; then exec sh "$here/native-build-fresh.sh" "$@"; fi
    exec repo cargo --store=shared --configuration=prototype -- "$@"
    ;;
  *) echo "unknown verb $verb" >&2; exit 2 ;;
esac
