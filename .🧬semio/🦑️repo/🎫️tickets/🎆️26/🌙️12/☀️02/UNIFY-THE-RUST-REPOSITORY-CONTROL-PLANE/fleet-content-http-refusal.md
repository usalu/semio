# Public fleet content-store refusals

The real German named-worker request to g1-m02 returned exit 2. It got past the health check and received HTTP 503 at the content-addressed store while preparing inputs. No worker acceptance was recorded. The displayed German sentence contained an English transport error. This differs from the earlier refusal at the cache health endpoint.

An HTTP content refusal now carries its resource address and bounded server reason. The fleet client formats the HTTP status and address in both supported languages and preserves the server's diagnostic and prior fault code. The regression exercises a real Response through the HTTP content implementation and the named operation client, with an independent Ajv fault-schema check. The original implementation reproduced the mixed-language diagnostic. The recovery and transport suites passed 13 tests and 89 assertions. Their fixtures now specify a worker platform when they exercise storage without a live worker registry.

[Observed public refusal](🗑️generated/routes/fleet-enrolled-real-retry-after-de.log) · [Regression evidence](🗑️generated/routes/fleet-content-refusal-red-context.log) · [Passing suites](🗑️generated/routes/fleet-content-refusal-transport.log) · [Physical materials](🗑️generated/routes/content-refusal-materials.json)
