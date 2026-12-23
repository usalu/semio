#!/bin/bash
# Runs one cargo invocation for the equation workspace under the documents writers' build lock. Usage: equation-build.sh <cargo args...>
cd "$(dirname "$0")" || exit 1
here="$PWD"; cd "$(git rev-parse --show-toplevel)/✏️s/🔌️plugins/➗️mathematical/🗿️artifacts/➗️equation" || exit 1
lock="$here/🗑️generated/cargo.lock.d"; mkdir -p "$here/🗑️generated"
until mkdir "$lock" 2>/dev/null; do sleep 20; done
repo capacity run --memory=1500 -- repo cargo --store=shared --configuration=prototype -- "$@"; status=$?
rmdir "$lock"; exit $status
