#!/bin/sh
cd /Users/ueli/Documents/semio
G=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️26/SEMIO-MCP-WORKING-END-TO-END/🗑️generated"
for t in codec_budget_vectors reading_a_missing_artifact a_catalog_only_gateway the_dialog_capability ui_dialog_open every_gateway_input_shape artifact_create_input_refuses an_invalid_artifact_id; do
  SEMIO_LANGUAGE=en repo test-rust "semio-os-mcp::$t" > "$G/gwt-$t.txt" 2>&1; echo "$t EXIT $?" >> "$G/gwt-summary.txt"
done
echo ALLDONE >> "$G/gwt-summary.txt"
