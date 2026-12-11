#!/usr/bin/env bash
# sequential native gumball-path confirmation, one cargo at a time (C:\t\gb)
D="$(dirname "$0")"
"$D/gbrun.sh" 2d g2d -p semio-s-artifact-fem-2d-editor --test editor_app gumball:: -- --test-threads=1
"$D/gbrun.sh" 2d gtr -p semio-s-artifact-fem-2d-editor-transient
"$D/gbrun.sh" 3d gplain -p semio-framework-value-clone-source-testing --test plain_fixed_array
"$D/gbrun.sh" 3d gderive -p semio-framework-value-derive --test cold_owner_quote
"$D/gbrun.sh" 3d gpers -p semio-framework-value-persistent
"$D/gbrun.sh" 3d gret -p semio-framework-value-retirement
"$D/gbrun.sh" 3d g3lib -p semio-s-artifact-fem-3d-editor --lib transient
echo done > "$D/🗑️generated/gb/ALLDONE"
