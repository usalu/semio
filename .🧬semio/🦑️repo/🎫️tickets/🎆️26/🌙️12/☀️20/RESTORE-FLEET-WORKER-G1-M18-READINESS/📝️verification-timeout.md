# Verification Timeout

The original `repo replica verify --json` returned exit 1 after its one-hour daemon response deadline: `Replica verify timed out waiting for the daemon`. It did not establish convergence or drift. The replica daemon continued to report running and its incoming queue had declined during the interval. Do not treat this timeout alone as evidence that the daemon stopped or restart it solely for the timeout; investigate the verification control channel and wait for the checkout backlog to drain before another full comparison.
