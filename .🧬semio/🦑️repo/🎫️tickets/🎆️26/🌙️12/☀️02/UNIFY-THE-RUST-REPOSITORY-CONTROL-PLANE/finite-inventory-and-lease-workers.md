# Finite Inventory and Lease Workers

Integrated macOS debug executable `6a036ce8fdb3f253aa3962ac8518e841546ddb8985d5852226dd74eb09190220` served both public worker switches. An independent POSIX driver checked six cases per switch using real inherited pipes. It observed kernel consumption of the request prefix before sending SIGINT, and observed the output thread before interrupting a saturated destination pipe. All twelve cases passed. The driver authenticated valid maximum-length responses and checked that refusal and interruption left stdout empty.

| Input or output state | Unit inventory | Lease report |
| --- | ---: | ---: |
| Incomplete after 8 s | 75 | 75 |
| Malformed at EOF | 2 | 75 |
| Interrupted input | 130 | 130 |
| Valid exact maximum | 0 | 0 |
| Extra byte after valid maximum | 2 | 75 |
| Interrupted full output pipe | 130 | 130 |

At the previous release, unit inventory timed out indefinitely in the test window, accepted an extra byte and failed to report cooperative interruption. Lease report also waited past the deadline and used the default signal disposition. The working tree reads the schema's byte and time limits and uses the framework's cancellable output writer. The entrypoint passes its real cancellation observer to the lease worker.

Both maintained Bun suites passed four focused tests each. The independent lease reporter matched the Rust report in English and German on real registry files. This replay exposed two nondeterministic test assumptions. A buffered parent write can finish before the worker reads it, and `parent_pid + 1` can name the short-lived worker itself. The maintained transport oracle now waits for kernel-confirmed consumption and the lease fixture keeps a real waiter alive for the duration of both observations. All three native unit-planner tests passed.

[Independent physical driver](qualify-unit-inventory-transport.py) · [Inventory replay](🗑️generated/routes/unit-output-integrated.log) · [Lease replay](🗑️generated/routes/lease-output-integrated.log)
