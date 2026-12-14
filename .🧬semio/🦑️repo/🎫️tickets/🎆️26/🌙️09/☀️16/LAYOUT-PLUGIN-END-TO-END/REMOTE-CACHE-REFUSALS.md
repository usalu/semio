# Remote Cache Client Refusal Counters

The fleet metrics runner imported a missing refusal reader. The client counter owner now records refusal reasons in the existing append-only machine ledger and reads those counts by the metrics catalogue names. HTTP 401, 403, 429, 502/504, 503 and 507 map to unauthorized, forbidden, throttled, gateway, busy and full; status 0 maps to unreachable because the current fetch boundary distinguishes no further reason and ignores AbortError. Existing aggregate refusal counts cannot be split retrospectively.

Direct import of the actual sidecar metrics module and reader passed in run 20261212T234646302Z-28650-9498r9. The focused Bun suite passed 4/4 in run 20261212T234702132Z-28912-3yf6cs, including persistence, excluded non-cache paths, neutral vectors and an independent Python model. The first attempted Bun test command was rejected before execution because it lacked the required ./ path prefix. No Cargo build or installer was started.
