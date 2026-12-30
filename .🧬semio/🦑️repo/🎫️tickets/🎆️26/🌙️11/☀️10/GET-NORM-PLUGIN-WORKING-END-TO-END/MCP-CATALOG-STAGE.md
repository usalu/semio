# MCP Catalog Stage

The held graph source and live MCP owner both referenced the absent catalog-stage module. The owner waits for a successful catalog stage before model publication and settles a failure when staging terminates. Restored a first-settlement gate with independently cancellable waiters and explicit refusal of nonzero stage status.

The owner import failed before restoration (run `20261220T091123465Z-70247-arvxgj`) and succeeded afterward (run `20261220T091204917Z-71624-xs2s9l`). New neutral status cases and a SQLite comparison plus cancellation test failed on the missing module (run `20261220T091143179Z-70937-01ej1d`) and passed after restoration (run `20261220T091223485Z-72186-y1eidh`: two tests, eight assertions). All 27 distinct direct relative static and literal dynamic imports in the MCP owner resolve on the live filesystem; the real owner import also verifies its eagerly loaded transitive runtime closure. Conditional dynamic transitive paths were not executed.
