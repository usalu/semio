#!/bin/sh
# 🧬️ Regenerates the schema scope catalogue (🔣️schema-catalog.json, 📓️schema-catalog.md) through its owner, `repo run repo-schema-commands:schema-generate`.
T="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️01/SOURCING-END-TO-END"
cd /Users/ueli/Documents/semio || exit 1
repo run repo-schema-commands:schema-generate --skip-cache > "$T/🗑️generated/reveal-delay-preference-schema-generate.log" 2>&1
echo "exit $?" >> "$T/🗑️generated/reveal-delay-preference-schema-generate.log"
