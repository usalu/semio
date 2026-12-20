# Retained admission recheck

Read-only sample at approximately 23:08 UTC, 2026-12-20. The current retry had no playground growth waiter. The product log showed recent 24 MiB and 131 MiB growth grants admitted in 0–1 seconds while compiling descriptor dependencies. It had not yet repeated the final 3072 MiB growth request in this attempt.

Capacity status reported 6974 MiB available, a 3276 MiB floor, a 1228 MiB pressure charge, 1603 MiB unrealized and budget headroom of minus 463 MiB. Running holders included repo-mcp:install at 1986 MiB observed, graph-service at 1536 MiB reserved, and MCP staging at 1310 MiB reserved. Load was 2.4 over 10 cores; current queue reasoning was memory or exclusive occupancy, not CPU. The system volume was in soft disk pressure cooling; direct `statvfs` showed 3511906304 bytes available in the active compiler image. These are point-in-time observations, not a forecast of the next final admission.

The established managed retry and fleet selection remain the supported route; no proven in-run operation forces a final-unit admission, and priority cannot create capacity. No process, policy, queue or cache action was taken.
