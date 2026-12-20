# Artifact route contract and native suite

The artifact route suite imported the removed `bridgeOwnedDocumentIdV1`. The current document census accepts a live map and marks individual owner objects committed with `commitDocumentCensusV1`; `committedDocumentIdV1` resolves exactly one committed owner. The current bridge census independently publishes a program handle in `plugin:app:instance` form and has no document override. The stale test now compares the current committed-map behavior to its SQLite oracle and checks the bridge's present handle contract separately. No legacy export was introduced.

Once the suite loaded, run `20261220T072315748Z-2-55v6hs` had 31 passes and two failures. The closed `DeferredPlan` schema omitted optional `ownerWindowId`, although the route emits and checks it and the neutral fixture already specifies it. The schema now includes that existing field. This fixes validation of a real window-bound plan; it does not change the route's ownership checks.

Full capacity-admitted native Bun run `20261220T072348315Z-2-qsy8gb` passed all 33 tests and 262 assertions, including the SQLite/AJV oracles and window ownership through prepare and commit. Logs are retained under the run IDs in `.cache/f/runs/`. This is a native suite result, not a browser or guest activation result.
