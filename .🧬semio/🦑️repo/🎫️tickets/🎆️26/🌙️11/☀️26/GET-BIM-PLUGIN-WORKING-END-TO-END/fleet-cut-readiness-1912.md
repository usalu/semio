# Fleet cut and receiver readiness

After the no-cut refusal `20261220T191205059Z-58596-e3d5vy`, a read-only observation found `.cache/f/replica-cut.json` for requester `g1-m15` at 6.4 seconds age with 23 cursors. The matching `replica-status.json` had the same wall stamp, `source=daemon`, `reason=fresh` and no listed backlog. The current reader accepts a cut up to 30 seconds old. The daemon had naturally renewed this sample; no restart, synthetic timestamp or other intervention is indicated. This is a point-in-time observation, not a guarantee of freshness at later dispatch.

A separate read-only `repo fleet why-not-ready g1-m08` returned `refused by the launcher check (replica-catching-up)`. Allow the receiving replica's owner to converge and recheck both requester cut freshness and receiver readiness before attempting the signed operation; readiness alone does not prove execution. No service, file or build was changed.
