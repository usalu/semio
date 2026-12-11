#!/usr/bin/env bash
D="$(dirname "$0")"
"$D/gbrun.sh" root gplain -p semio-framework-value-clone-source-testing --test plain_fixed_array
"$D/gbrun.sh" root gderive -p semio-framework-value-derive --test cold_owner_quote
"$D/gbrun.sh" root gpers -p semio-framework-value-persistent
"$D/gbrun.sh" root gret -p semio-framework-value-retirement
echo done > "$D/🗑️generated/gb/ALLDONE2"
