# Plugin group entries

Restored the missing lifecycle owner. Catalog entries take priority over retained entries; live local manifests contribute current tags and dependency edges, with catalog-only edges retained. Hub catalog program instances are excluded from local group membership. Source availability is checked before retaining an unloaded entry, with cancellation also interrupting a pending list request.

Focused run 20261226T212510295Z-19762-wki25c passed 17 tests and 25 assertions across group entry, planning, and step suites. A neutral JSON case and SQLite check cover membership; existing graphlib coverage verifies dependency order. The release worker owns the Vite link retry.
