P="✏️s/🔌️plugins/📕️norm"; R=/Users/ueli/Documents/semio; T="$R/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️10/GET-NORM-PLUGIN-WORKING-END-TO-END"; export T
[ "${FIELDS:-}" ] && { sh "$X/om/fields-cycle.sh" || exit 1; }
rm -rf $X/om/shadow; cd "$T"; sh $X/om/pause-copy.sh; $BUN $X/om/build-pause-copy.ts --shadow=$X/om/shadow 2>&1 | grep "REFUSED \|refused\|undo"
$BUN $X/om/pause-run.ts $X/om/shadow decoder-close ${1:-number-classes} | grep "en1998\|zeros\|classes\|REF\|block"
F=$X/om/final; (cd $X/om/shadow && tar cf - .) | (cd $F && tar xf -)
