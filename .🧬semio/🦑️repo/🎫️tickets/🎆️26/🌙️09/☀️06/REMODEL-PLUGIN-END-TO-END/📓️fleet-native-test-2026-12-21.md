# Fleet native test submission

Run `20261221T112127739Z-5413-essgvv`, session `99045`, requested `repo fleet run --on=any --capability=run --memory=1536 --seconds=1800 run --configuration=prototype @semio-tech/remodel-remodeling-rs:test` with `SEMIO_FLEET_RUN_FALLBACK=off`. The live catalogue authorizes `run` and its one task argument. The artifact test target selects all Cargo packages in the remodeling family, a broader run containing both requested regressions. It cannot pass an exact test filter through the closed fleet run arguments.

The launcher reported promoted implementation snapshot `e5a929d296ec`, read the replica cut, chose the worker phase and began opening the content session. No worker acceptance, source-cut digest or test result was yet observed. The browser acceptance requires target arguments that this operation cannot carry.

The operation exited 2 before worker acceptance: `no worker could take the operation: the cache health endpoint returned HTTP 503`. No worker task ID, submitted source digest or test result was issued. Local fallback remained disabled.

At 16:42:22 UTC the gate-matched native fleet entry with the explicit existing mount `SEMIO_FLEET_STORE_ROOT=/Volumes/semio-store` read fresh hardware samples. It reported 23 workers, 15 free, roughly 109 free CPU cores, and 125.6 GB available fleet memory. The same report showed no published source scheduler and zero remote execution slots or registered workers. The read-only `fleet why-not-ready` command for two free hosts returned that no fleet store was configured even with that mount override. The hardware samples do not establish that work can be accepted or that source and cache prerequisites are current. Local progress continued.
