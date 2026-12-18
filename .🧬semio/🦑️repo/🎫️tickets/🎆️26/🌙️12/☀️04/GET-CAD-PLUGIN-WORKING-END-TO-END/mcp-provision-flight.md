# MCP Provision Flight

Each MCP stdio process previously used its own process-local promise map for dependency provisioning. Independent processes could therefore launch separate `dependencies ensure` children. The gate now takes an exclusive repository lease in machine state keyed by the canonical checkout, rechecks the dependency stamp while holding it and only then launches the owned child. Waiters retain independent abort signals and independently evaluate their environment and stamp; a cancelled or stale request does not receive another caller's result. The lease is released in a `finally` block. An existing owned-command parent-death sentinel registers children, but its registration is best effort, so abrupt parent loss remains a limitation.

A focused test was added for two independent provisioning calls, stamp recheck and cancellation of a waiting caller using the real lease owner. It has not been run; no interprocess or actual parent-loss result is claimed.
