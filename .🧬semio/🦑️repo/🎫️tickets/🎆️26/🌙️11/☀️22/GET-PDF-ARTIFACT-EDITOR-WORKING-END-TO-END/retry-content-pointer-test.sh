#!/bin/sh
d=$(dirname "$0")
out="$d/🗑️generated/content-cargo5.log"
: > "$out"
for attempt in 1 2 3 4 5 6; do
  sh "$d/native-cargo.sh" test -p semio-s-artifact-stdio-pdf-page-editor-tests -- pointer_down page_window_declares masks_forms_transitions a_restyle_of_the_wrong every_binding_a_pdf17_pane the_object_domain_enumerates >> "$out" 2>&1
  code=$?
  echo "attempt=$attempt exit=$code" >> "$out"
  [ "$code" -eq 0 ] && break
  grep -q "^error\[" "$out" || break
  sleep 300
done
echo "final exit=$code" >> "$out"
