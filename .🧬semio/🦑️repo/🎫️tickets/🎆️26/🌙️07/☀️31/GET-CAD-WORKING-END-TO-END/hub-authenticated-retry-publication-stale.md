# Authenticated Hub retry: stale publication and owned continuation

The current retry trace `🗑️generated/cad-managed-after-queue-timeout-2-hub-authenticated.stderr.log` records an Nx `build.graph.publication-source-stale` refusal for source manifest `703f93a9d5e23a674daa02f39a6a35f49b6921109c7625e8f6fe92aa3b66e3e3`, with 244 changed files. The preceding run reports one fleet unit restored and 16 compiled. This is a graph publication gate refusal; it does not establish that the named authenticated CAD test started or passed.

The existing Repo owner automatically reports `Restarting with the current implementation (2 of 6)`, retains its 2384 MiB two-job run grant, and begins capturing a consistent source snapshot. The latest sampled trace remains at that capture; its subsequent child identity and terminal are not established. The preceding sampled process lineage included run PID 76100 and its Nx command PID 82223; those identities are not asserted for the replacement. Repo scheduler still lists `os-hub-ts:two-client-e2e#e3b4e680aabe@7239fcbc6de7eb9b` running with 4098 MiB scheduler reservation and no queued scheduler jobs.

The running continuation is the current owner. Its source capture, graph publication and actual test result remain pending. No duplicate test, compile, reset or source edit was initiated by this audit.
