# Missing test fixtures

Restored boot readiness failure vectors and image holder-census vectors, and corrected the runner test import and signature to the current native probe owner. Boot readiness passed 13 Vitest tests. All eight census cases passed the actual pure census validator; the full runner test requires a repository-issued process invocation and was not completed in the lightweight direct runner.

Restored Forms try-value address vectors covering JSON Pointer escaping and filter, row offset and column offset. The actual target test passed, including Ajv schema validation and the fast-json-patch oracle. No native build ran.
