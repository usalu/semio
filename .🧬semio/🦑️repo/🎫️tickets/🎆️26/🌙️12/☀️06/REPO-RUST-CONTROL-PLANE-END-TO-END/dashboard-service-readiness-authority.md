# Preserve service readiness when starting dashboard tasks

The Rust terminal previously removed a declared service from a dependent task's start request when its local session projection contained a live row with the same command ID. The daemon is responsible for matching service identity and build tool, reusing an existing process, and waiting for declared readiness. The removed service bypassed that gate. An operator could start the dependent task before its service was ready, or send a queued start after reconnect with its prerequisite absent.

The launcher now sends every declared service with the task. The daemon can reuse a matching running service, wait for its readiness, or start a service when it has no reusable process. Primary task coalescing continues through the existing command identity check.

The closed JSON fixture covers eight combinations of local service state and immediate or queued delivery. The headless terminal event regression starts the task through the launcher and inspects the sent or queued `SpawnGroup` service and member identities. The SQLite model observed six missing prerequisites before the change in run `20261216T113032903Z-49772-mj9p62` and reproduced all eight expected requests after it in `20261216T113043682Z-49989-e13zno`. Ajv validated the fixture against its schema in `20261216T113056083Z-50334-eyy11c`.

The existing daemon group integration laws cover waiting for readiness and reusing a running service. Source review confirms the reuse branch sets the same readiness gate as a newly started service for a declared readiness probe.

The exact-source terminal runner's `--service-readiness` law passed all eight scenarios in `20261216T121846659Z-41181-bn2ixt` using the authenticated qfeac0c dependency archives. It used the real launcher event handlers and compared the production CLI dry-run plan renderer against the emitted service identity and readiness port and path. It recorded sent and queued requests in memory, without executing the CLI dashboard route, the daemon, or any of the services. The verification covered the host build and its headless event path.

Pinned Rustfmt parsed the terminal reducer and launcher regression in `20261216T113200654Z-51888-h1h235`. The focused and aggregate headless modes assembled the exact test and neutral fixture in `20261216T113200610Z-51889-qa2er9`.

On the final fixture bytes, Ajv validated the closed schema in `20261216T122557577Z-66694-16giwz`.
