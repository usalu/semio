#!/bin/sh
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️10/GET-NORM-PLUGIN-WORKING-END-TO-END"
cd /Users/ueli/Documents/semio
mkdir -p "$T/🗑️generated"
for c in 🔗️demo-referential-integrity 🧾️operation-consistency 🩹️sparse-patch 🪆️nested-edit 🧭️edit-bindings 🧭️payload-bindings 🧬️mutation-aggregate 📥️insert-bindings; do
  n=d-$(printf '%s' "$c" | sed 's/[^a-z-]//g')
  sh "$T/run-norm-case.sh" long run "✏️s/🔌️plugins/📕️norm" "$c" "$n"
done
