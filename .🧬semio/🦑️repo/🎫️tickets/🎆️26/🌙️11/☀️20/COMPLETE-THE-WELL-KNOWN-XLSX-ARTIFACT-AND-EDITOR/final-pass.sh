#!/bin/zsh
# 🏁 One sequential acceptance pass over one source state: waits for a running acceptance, rebuilds and publishes the wasm, then runs every step; reports whether the fingerprinted sources changed meanwhile.
# Usage: final-pass.sh <serve-url>
T=${0:A:h}; R=/Users/ueli/Documents/semio; O=$T/🗑️generated/acceptance; mkdir -p $O
P=$R/🧰️framework/🛍️products/💻️os/🔨️modules
paths=($P/🔌️plugin $R/🧰️framework/🔨️modules/🌱️value $P/🏪️store $P/📺️renderer $R/✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx $R/✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📰️xml $R/✏️s/🔌️plugins/🗄️stdio/📇️registry)
prints() { find $paths -type f \( -name '*.rs' -o -name '*.ts' -o -name '*.tsx' \) -print0 | sort -z | xargs -0 shasum; }
while pgrep -f 'xlsx-acceptance.sh http' > /dev/null; do sleep 15; done
prints > $O/sources-before.txt; print -r -- "[final] start $(date '+%H:%M:%S') sources $(wc -l < $O/sources-before.txt) $(shasum < $O/sources-before.txt | cut -c1-12)"
$T/details-rebuild-publish.sh > $O/rebuild.log 2>&1; code=$?
print -r -- "[final] wasm rebuild exit=$code $(date '+%H:%M:%S')"
[ $code = 0 ] || exit $code
$T/xlsx-acceptance.sh ${1:?serve url required}; code=$?
prints > $O/sources-after.txt
print -r -- "[final] sources changed during the pass: $(diff $O/sources-before.txt $O/sources-after.txt | grep -c '^>')"
diff $O/sources-before.txt $O/sources-after.txt | grep '^>' | sed "s|$R/||" | cut -c44- | head -40
print -r -- "[final] end $(date '+%H:%M:%S') exit=$code"
exit $code
