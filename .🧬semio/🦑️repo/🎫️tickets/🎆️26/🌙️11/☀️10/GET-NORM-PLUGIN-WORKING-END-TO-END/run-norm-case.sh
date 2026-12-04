#!/bin/sh
# usage: run-norm-case.sh <level> <facet> <standard-dir> <case-dir> <log-name>
cd /Users/ueli/Documents/semio
N="✏️s/🔌️plugins/📕️norm/🗿️artifacts"
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️10/GET-NORM-PLUGIN-WORKING-END-TO-END/🗑️generated"
level=$1; facet=$2; s=$3; c=$4; name=$5
scope="norm/$name"
if [ "$facet" = "run" ]; then facetargs=""; else facetargs="--facet $facet"; fi
SEMIO_TEST_OUTPUT_SCOPE="$scope" repo ./🧰️framework/🛍️products/🦑️repo/🔨️modules/🧪️test/📜️script.ts cases "$N/$s/🏅️standards/🔖️1/🪆️subsets/✳️any" $level $facetargs --case "$c" > "$T/$name.out" 2> "$T/$name.err"
echo "exit $?" >> "$T/$name.out"
H=$(printf '%s' "$scope" | shasum -a 256 | cut -c1-24)
echo "$H" > "$T/$name.hash"
