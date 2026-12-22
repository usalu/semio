# Snapshot Graph Service

The active immutable MCP build `20261220T225315029Z-64048-ol0568` has a graph-service grant for PID 82133 and snapshot checkout `/Users/ueli/.l/3f08/s/repo-2`, with matching run session and 1,536 MiB reserved. Official `repo service host status --json` from that checkout resolved PID 82133, endpoint tag `5aa299642f24`, queue 0, in-flight 0, one completed plan and one client. Whether the status request itself accounts for the client was not established. The live checkout service is a separate PID 53549.

The documented `repo service host stop` drains requests; its command resolves the service by checkout root and applies a run-client refusal check without force. This does not independently prove whether the ongoing build will later request the service again or what happens to its receipt in that event. No service was stopped or otherwise changed.
