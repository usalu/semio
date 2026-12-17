# Fleet cache health failure provenance

The installed cache status sampled all three advertised probes as HTTP 503 at 06:25 UTC. The bounded source-level health probe at 06:32 UTC used the resolved credentialed transport and returned a connection failure without an HTTP response. The two observations do not identify a common failing layer. They provide no evidence that the worker received an operation. The live probe reports only configuration presence and the typed health result.

The requester now keeps a closed cause for a missing server key, an outer sealed transport refusal, and a reply that cannot be opened. The sealed client attaches the cause to the actual response object it creates. An unsealed response header cannot assign a cause. The requester cancels the response body and retains only the status, the validated retry hint and the closed cause. Its sealed health transport has a 64 KiB response ceiling. Normal content requests keep their existing ceiling.

The fixture first reproduced the loss of the sealed cause under run `20261217T062859908Z-57975-jx76mr`. The real sealed fetch and Ajv confirmed all four schema cases, including the spoofed plain header. In the broader run, the named-operation fixture stopped at worker checkout because it still modeled the older generic readiness port. The fixture now issues the selected worker's named readiness observation so it can exercise the cache boundary. Production placement still requires the named observation.

The sealed transport suite passed 11 tests in run `20261217T063304826Z-60794-g9rlsx`, including the bounded chunked reply test. Its optional OpenSSL comparison was skipped. Python and WebCrypto reference checks passed. The live probe ran under a 256 MB Repo reservation as `20261217T063235603Z-60411-57di8c`. There was no worker dispatch or release activation.

The offload cache health, retry and contract suites passed 11 tests and 125 assertions in `20261217T063419993Z-61720-difeo2` under a 256 MB reservation. Explicit `./` paths completed the same Bun test workload in 2.70 seconds, down from 20.91 seconds with positional filters. The scoped diff check passed.
