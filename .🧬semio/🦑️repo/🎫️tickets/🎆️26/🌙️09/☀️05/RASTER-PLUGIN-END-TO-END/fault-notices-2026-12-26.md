# Raster fault notices, 2026-12-26

The broad Bun sweep found three user-facing JSON import refusals without notices and 14 format-loss diagnostic identifiers. Added English and German notices for malformed JSON, oversized embedded images, and the 512-change import limit. Classified the format-loss identifiers as non-refusals: their diagnostic tables already provide English and German descriptions.

Focused fault-notices suite: 7 passed, 0 failed, 2,469 assertions (`repo tools exec --light bun -- test ./✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/📢️fault-notices/🟦️.ts`). No compiler was run.
