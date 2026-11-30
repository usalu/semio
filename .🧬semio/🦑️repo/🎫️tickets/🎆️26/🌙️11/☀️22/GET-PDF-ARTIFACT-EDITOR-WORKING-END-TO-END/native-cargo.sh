#!/bin/sh
set -eu
ticket=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
root=$(CDPATH= cd -- "$ticket/../../../../../../.." && pwd)
workspace="${NATIVE_CARGO_DIR:-$root/✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf}"
command=$1; shift
case " $* " in *" --manifest-path "*) exec repo cargo --store=shared --configuration=prototype -- "$command" "$@";; esac
exec repo cargo --store=shared --configuration=prototype -- "$command" --manifest-path "$workspace/Cargo.toml" "$@"
