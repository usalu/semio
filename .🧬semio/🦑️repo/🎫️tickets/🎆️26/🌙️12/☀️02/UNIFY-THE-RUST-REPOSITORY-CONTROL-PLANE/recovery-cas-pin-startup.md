# Recovery Seed CAS startup

The failing Recovery Seed log recorded six startup retries because the CAS guard imported `casPinnedBytesSinceV1` while the replica’s pin module lacked that named export. The current replica defines the function in the CAS pin owner and the guard imports it directly from that file. [Earlier loader refusal](🗑️generated/policy-subset-green.log)

The actual Recovery Seed `repo --lang=en capacity status --json` command opened the build door, returned a 169,616-byte capacity document, and exited zero with empty stderr. The JSON contains the host, active grants, waiters and admission evaluation. The source pair had already converged when verification began. [Capacity response](🗑️generated/recovery-cas-pins-capacity.json) · [Diagnostic stream](🗑️generated/recovery-cas-pins-capacity.stderr)

A second actual Recovery Seed command, `capacity run --memory=256 --jobs=1 -- /usr/bin/true`, reached the normal admission queue. The scheduler accounted for older grant records and waited on host memory pressure and swap. The private 16-second smoke withdrew with SIGINT and returned 130 before the command body started. This exercised the startup path of the original failing gate. [Admission startup](🗑️generated/recovery-cas-pins-run.stderr) · [Terminal smoke receipt](🗑️generated/recovery-cas-pins-smoke.json)
