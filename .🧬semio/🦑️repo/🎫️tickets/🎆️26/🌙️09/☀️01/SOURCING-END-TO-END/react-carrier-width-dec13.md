# React Carrier Width — 2026-12-13

Managed cut `29317a1341d99052e6b3c4501ae9168d33900a630225d3ced56009ebde5e9dbb` staged three components. Its final curation inference failed E0425: grid referenced `plugin_app_close_prelude::PAGED_TEXT_CARRIER_LEAF_BYTES`, absent from the prelude. The owner was cancelled after the first failed pass; its session exited 130. The owner log recorded no other compiler diagnostic. Browser readiness and History were not reached.

The window-transient owner now names the existing conservative `(UI_TEXT_MAX_BYTES - 3) * (1 + UI_FIXED_LIST_ITEMS)` leaf width and uses it in its existing node estimator. The plugin close prelude reexports the same value for the grid byte budget. No leaf size or budget was widened.

A neutral ASCII/multibyte fixture drives a Rust law that reconstructs the source and checks the actual carrier tree against the estimator. This law has not been compiled yet. The independent SQLite and Python UTF-8 packing oracle passed both fixture cases; static pre-repair export check failed and passed after the repair. `repo limits` passed with one pre-existing near warning for the plugin crate.
