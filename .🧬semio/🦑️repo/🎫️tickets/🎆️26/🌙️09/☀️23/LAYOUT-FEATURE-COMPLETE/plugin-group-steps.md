# Plugin group steps

Restored the missing lifecycle group step runner. It executes the dependency plan sequentially, waits and retries in-flight operations, reports each completed operation, and stops on failure, refusal or cancellation with the affected plugin and completed count.

Neutral status cases and a SQLite outcome oracle plus cancellation, waiting and exception tests pass (run 20261226T185159800Z-37633-dnoucx, four tests and 42 assertions). The frontend Vite retry remains the integration check.
