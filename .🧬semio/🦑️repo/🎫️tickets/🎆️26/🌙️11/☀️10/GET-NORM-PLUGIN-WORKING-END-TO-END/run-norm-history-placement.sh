#!/bin/sh
A="/Users/ueli/Documents/semio/✏️s/🔌️plugins/📕️norm/🗿️artifacts"
G="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️10/GET-NORM-PLUGIN-WORKING-END-TO-END/🗑️generated/din16798"
run() { repo capacity run --memory=2600 --cpu=1 -- repo cargo --store=shared --configuration=prototype --parallelism=1 -- test --offline --locked "$@"; }
cd "/Users/ueli/Documents/semio/✏️s/🔌️plugins/📕️norm" && run -p semio-s-plugin-norm-app-surface-entity-editing typed_values > "$G/seq-typed.out" 2> "$G/seq-typed.err"; echo "typed_values rc=$?" >> "$G/seq.status"
for n in din16798 din18599 vdi3805 din4108 iso16757 en1990 en1991 en1992 en1993 en1994 en1995 en1996 en1997 en1998 en1999; do
  d=$(ls -d "$A"/*"$n") ; cd "$d" || continue
  run -p semio-s-artifact-norm-$n-editor --test integration history_edits > "$G/seq-$n-hist.out" 2> "$G/seq-$n-hist.err"; echo "$n history rc=$?" >> "$G/seq.status"
  run -p semio-s-artifact-norm-$n-editor --lib placement > "$G/seq-$n-place.out" 2> "$G/seq-$n-place.err"; echo "$n placement rc=$?" >> "$G/seq.status"
done
echo done >> "$G/seq.status"
