#!/bin/sh
# like run-norm-case.sh, but the case run holds a machine capacity grant so it queues instead of being cancelled by the warden
cd /Users/ueli/Documents/semio
N="✏️s/🔌️plugins/📕️norm/🗿️artifacts"
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️10/GET-NORM-PLUGIN-WORKING-END-TO-END/🗑️generated"
level=$1; facet=$2; s=$3; c=$4; name=$5
scope="norm/$name"
case "$s" in ✏️s/*) owner="$s";; *) owner="$N/$s/🏅️standards/🔖️1/🪆️subsets/✳️any";; esac
if [ "$facet" = "run" ]; then facetargs=""; else facetargs="--facet $facet"; fi
SEMIO_TEST_OUTPUT_SCOPE="$scope" repo capacity run --memory=2048 --cpu=1 -- repo ./🧰️framework/🛍️products/🦑️repo/🔨️modules/🧪️test/📜️script.ts cases "$owner" $level $facetargs --case "$c" > "$T/$name.out" 2> "$T/$name.err"
echo "exit $?" >> "$T/$name.out"
