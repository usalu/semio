# Repository Framework Type Fixes

Restored compile-health repository and failure policy (values documented in `CLEAR-WORKFLEET-BLOCKERS/result-hlt.md`, key length 200 follows the existing 400-character message limit), uploader result accounting type, graph read-sizing reach ceiling, and local-output abandoned threshold. The existing fixture explicitly specifies 604799999 ms as one millisecond below the latter threshold.

Targeted Bun tests: 24 passed across compile-health failures, graph reach sizing and local-output cleanup, including the independent Python oracle and schema validation.
