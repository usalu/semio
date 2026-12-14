# Fleet Capability Current Check

At 21:40 UTC on 2026-12-10, repo remote-execution status reported a configured darwin-arm64 endpoint from fleet facts generation 13, but its capability and execution probe returned ECONNRESET and reachable=false. The current fleet summary likewise reported its fleet reader connection reset and worker reader timeout. No newly published worker capability or exact current catalog output was established.

The exposed fleet-run operations do not include catalog generation. The previously documented SEMIO_OFFLOAD=distribute applies to eligible Cargo actions and does not establish a remote execution path for the complete s-dev-composition:generate target. Fleet counters and old local output files are historical evidence, not proof of a new matching catalog.

The same current summary reported 161,640,448 host bytes free. No build or retry was started.
