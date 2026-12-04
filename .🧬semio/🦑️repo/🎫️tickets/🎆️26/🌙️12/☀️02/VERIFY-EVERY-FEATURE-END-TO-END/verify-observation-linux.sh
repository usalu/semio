#!/usr/bin/env bash
set -euo pipefail

repo_command="${1:?}"
case_file="${2:?}"
cd /mnt/semio-check
artifact="$(mktemp -d .cache/physical-file-test.XXXXXX)"
trap 'rmdir -- "$artifact"' EXIT
export SEMIO_TEST_ARTIFACT_DIR="$PWD/$artifact"
"$repo_command" --lang=en tools exec --light bun -- test "$case_file"
