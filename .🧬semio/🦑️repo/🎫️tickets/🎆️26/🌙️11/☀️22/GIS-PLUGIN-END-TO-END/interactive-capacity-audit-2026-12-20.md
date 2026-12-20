# Interactive Service Capacity Audit

At 04:44 UTC the repository capacity ledger showed four app-owned interactive grants at 1,024 MB each. Three reported about 200 MB each. The fourth owned the live native MCP build, which held a separate 1,210 MB staging grant.

The host-capacity decision's childless-idle reclaim condition excludes interactive-service grants. The gate can mark a live service as serving so its settled charge follows the configured observed-footprint accounting. This does not release the session grant. The application session owns its heartbeat and lifecycle. The read-only audit found no supported operator action to release these grants while maintaining their connections, or to drain only this checkout's auxiliary SemioWork background jobs while preserving active fleet replication.

Decision policy and gate source anchors were checked in run 20261220T044805584Z-61209-uaauj8. The team left the live workers and app sessions intact and continues the direct acceptance runs.
