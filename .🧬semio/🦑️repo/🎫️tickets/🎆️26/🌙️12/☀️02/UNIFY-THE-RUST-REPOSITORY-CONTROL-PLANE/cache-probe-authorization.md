# Cache protocol authorization under partial outages

The previous public status marked a reachable cache's HTTP 503 replies as credential rejection. A real loopback fixture failed against that behavior. Authorization is now true for the cache protocol’s successful read or authenticated miss, false for HTTP 401 or 403, and null for an unavailable or inconclusive response. Across protocols one explicit denial yields false, unanimous confirmed access yields true, and partial evidence yields null. Reachability, storage capacity and the actual HTTP status remain available independently.

Six neutral scenarios passed through real loopback HTTP and the closed public schema under Ajv. SQLite independently reproduced all six aggregate judgments. Four TypeScript status tests passed with 45 assertions and all five Rust status tests passed.

The frozen e86a9ccc94ef successor executed the normal public command against the enrolled cache. It returned 503, 404 and 503 for the three protocol checks. The native report marked their authorization null, true and null, and the aggregate null. This successor is newer than the pending optimized macOS release.
