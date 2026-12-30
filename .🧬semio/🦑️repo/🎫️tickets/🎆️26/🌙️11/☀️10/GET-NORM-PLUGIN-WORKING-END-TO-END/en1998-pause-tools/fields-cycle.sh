# FIELDS=1 only: renews en1998-schema-fields.patch; fields/a must hold the state before the step en1998-fields with everything the twin generator reads.
P="✏️s/🔌️plugins/📕️norm"; R=/Users/ueli/Documents/semio; T="$R/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️10/GET-NORM-PLUGIN-WORKING-END-TO-END"; export T
rm -rf "$X/om/fields/a/$P/🗿️artifacts/🫨️en1998"; cp -c -R "$R/$P/🗿️artifacts/🫨️en1998" "$X/om/fields/a/$P/🗿️artifacts/"; find $X/om/fields/a -type l -exec unlink {} \;
. $X/om/fields-run.sh; cd $X/om/fields; git -c core.quotepath=false diff --no-index --no-prefix --no-renames --no-color a b > $X/om/new-fields.patch; [ $(grep -c "^diff " $X/om/new-fields.patch) -ge 1117 ] && cp $X/om/new-fields.patch "$T/en1998-schema-fields.patch"
