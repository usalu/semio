#!/bin/sh
A="/Users/ueli/Documents/semio/✏️s/🔌️plugins/📕️norm/🗿️artifacts"
for p in "🌍️en1997:semio-s-artifact-norm-en1997-diff:h-en1997-diff" "🫨️en1998:semio-s-artifact-norm-en1998-diff:h-en1998-diff" "🪶️en1999:semio-s-artifact-norm-en1999-diff:h-en1999-diff" "🫨️en1998:semio-s-artifact-norm-en1998-model:h-en1998-model"; do
 d=${p%%:*}; r=${p#*:}; c=${r%%:*}; n=${r#*:}
 cd "$A/$d" && repo capacity run --memory=2400 --cpu=1 -- repo cargo --store=shared --configuration=prototype --parallelism=1 -- build --offline --locked -p $c > "/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️10/GET-NORM-PLUGIN-WORKING-END-TO-END/🗑️generated/norm-unit-ceiling/$n.log" 2>&1; echo "rc=$?" >> "/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️10/GET-NORM-PLUGIN-WORKING-END-TO-END/🗑️generated/norm-unit-ceiling/$n.log"
done
