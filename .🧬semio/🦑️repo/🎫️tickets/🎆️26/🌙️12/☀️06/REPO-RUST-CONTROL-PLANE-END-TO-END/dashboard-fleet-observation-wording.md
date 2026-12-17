# Dashboard Fleet observation wording

The Fleet overview now labels setup readiness and the age of the setup record. The ready count uses the same terminology. These are observations from the roster, and the registered worker action still hands the selected origin to the existing dispatch path. No placement decision moved into the dashboard.

The drill-down now describes the worker diagnosis as last observed when the store is refreshing saved data or cannot read the store. A current or partial observation retains current wording. Saved refusal and recent-work details remain available. The [fleet liveness audit](dashboard-fleet-liveness-authority.md) records the source boundaries.

The neutral fixture covers current, partial, saved-refreshing and saved-unavailable observations in English and German. The existing Fleet test harness mounts a real render case for each. The two overview goldens were updated without changing column widths. SQLite matched the four store classifications. The [isolated Rust probe](dashboard-fleet-wording-proof.py) passed eight bilingual cases and checked both overview alignments in Repo run `20261217T054750541Z-24920-wwql9i`. It compiled the live selection branch with the exact catalogue strings, using a local string-formatting double.

The full dashboard and physical Windows, Linux and devcontainer rendering were not exercised. No dashboard process ran.
