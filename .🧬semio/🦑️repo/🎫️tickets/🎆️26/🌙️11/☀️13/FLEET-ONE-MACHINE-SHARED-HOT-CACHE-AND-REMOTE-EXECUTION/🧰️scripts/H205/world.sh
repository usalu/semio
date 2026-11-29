#!/bin/zsh
# H205: world = live + SP/H203/s2 + this stage (build table three-way merged). cwd = checkout.
SP=/private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad
B="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🗂️suites/🔣️.json"
rm -rf $SP/H205/world $SP/H205/m; mkdir -p $SP/H205/world $SP/H205/m
cp -R $SP/H203/s2/tree $SP/H205/world/tree; cp -R $SP/H205/stage/tree/. $SP/H205/world/tree/
base=$(python3 -c "import json;print(json.load(open('$SP/H203/s2/stage.json'))['bases']['$B'])")
cp "$SP/H205/stage/tree/$B" $SP/H205/m/ours.json; cp $SP/H203/s2/base/$base $SP/H205/m/base.json; cp "$SP/H203/s2/tree/$B" $SP/H205/m/theirs.json
git merge-file -p $SP/H205/m/ours.json $SP/H205/m/base.json $SP/H205/m/theirs.json > $SP/H205/m/merged.json; echo "build table merge conflicts: $?"
cp $SP/H205/m/merged.json "$SP/H205/world/tree/$B"
