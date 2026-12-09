# Scenario Navigation Route

The time-travel harness discarded a scenario's pathname, query and fragment when constructing the browser route. It now applies the scenario route to the configured serve origin, sets the plugin query parameter to the authoritative scenario variant, and leaves universal routes unchanged. A `--serve` value overrides the origin while the scenario supplies the route.

The fixture covers the CAD editor query, an overridden origin, a non-root path and fragment, duplicate plugin parameters, and a universal URL. The independent JSDOM URL parser checks the resulting URLs; a configure-level test covers `--serve` and `--universal`. The focused `repo test-file` run first failed with the missing CAD query on snapshot `88d16450c19b`, then passed both tests (5 assertions) on snapshot `db3dafc44573`; all 13 files used by the passing run remained unchanged on the live tree.
