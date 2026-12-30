# Fleet machine observations

The console joins the worker-status registry with the store's physical origin directories and mesh roster by origin. It uses eight parallel readers to open each origin’s small host and readiness records. The registry contributes a machine's declared host and hardware before it reports. Current host reports establish availability and provide CPU and memory. Readiness provides a second availability signal after the host report expires. A mesh roster publication supplies identity and platform without establishing host availability. Observed machines have no control route unless the console has a separately configured authenticated peer for that origin.

The local machine ID comes from the machine-state facility's `f/machine.json`. The console resolves the store through the existing dashboard fleet reader and sends only projected inventory and metrics. The machine-state key, the store path and the registry's network addresses and power binding references stay out of the machine rows. Fleet servers are included even though the readiness worker list excludes server origins for scheduling.

On December 20 the mounted store contained 23 physical origin directories, including one server. It provided 21 readiness publications, 11 under 120 seconds old at the sample. The checked-in registry declared 21 machines. Together the sources identified 23 unique origins. These counts describe the inspection and can change with fleet activity.

`machine-contract.cjs` uses an isolated fixture store and Ajv to check CLI/web wire compatibility, live and stale records, unobserved catalog metadata, read-only status and server origins.

The black-box test reproduced the missing server against the preceding binary and passed against the rebuilt dashboard.

A later inspection found 21 matching host reports. The server and g1-m04 were publishing current telemetry even when their readiness records left them offline in the former console. The updated reader uses the host-status schema’s 120-second threshold and leaves historical ring reads to the dedicated fleet dashboard.

The rebuilt dashboard passed the expanded Ajv fixture with fresh host-only CPU and memory, readiness fallback, stale telemetry omission and mesh-only membership.
