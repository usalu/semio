# Native adopted-grant accounting

The Warden observed both an `unadmitted-run` synthetic grant and an explicit maintenance grant for the same boot, PID and process start, creating a duplicate reservation. TypeScript `readGrants` already suppresses the synthetic accounting row when a matching explicit, non-lent, non-foreign row exists. Native status and locked admission roster lacked that rule.

A shared native helper now applies the identity filter in both readers. The locked roster performs existing waiter/transition checks before filtering its returned accounting view; neither physical grant is deleted or rewritten. Foreign and lent rows and owners differing in boot, PID or start remain charged. Records without a complete owner identity remain charged. The shared neutral fixture covers 12 identity and retention cases, including zero boot; its independent Python oracle passed `20261212T115246716Z-81057-auis5p`. Native tests cover the same fixture and actual locked physical records, but have not yet been compiled or run. Existing daemon processes were not restarted or modified.


SQLite 3.50.4 independently matched the expected ordered chargeable grant IDs and the Python oracle in all 12 neutral cases in `20261212T124521140Z-82167-4anwak`. The [SQLite cross-check](norm-workflow-independent-sqlite-2026-12-12.py) uses a correlated anti-join on exact process identity.
