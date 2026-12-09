#!/bin/sh
set -eu
ticket=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
cd "$ticket/../../../../../../.."
exec repo capacity run --memory=1024 -- repo tools exec --light bun -- "$ticket/serve-pdf-native.ts"
