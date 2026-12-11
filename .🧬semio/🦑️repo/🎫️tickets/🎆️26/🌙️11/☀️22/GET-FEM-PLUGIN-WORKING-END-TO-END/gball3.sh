#!/usr/bin/env bash
D="$(dirname "$0")"
"$D/gbrun.sh" root gplain2 -p semio-framework-value-clone-source-testing --test plain_fixed_array
"$D/gbrun.sh" 3d g3lib2 -p semio-s-artifact-fem-3d-editor --lib transient
echo done > "$D/🗑️generated/gb/ALLDONE3"
