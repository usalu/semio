# Retained Hub Session Repair

Restored the in-child retained session callback with live broker, source, run and publication scopes. The publication identity is checked before and after the callback, and the child is stopped and finished on completion or failure. The ready receipt now borrows the source root through the existing retained source scope. The existing managed readiness emission remains intact.

Focused repo-managed Bun tests: session and readiness suites, 15 passed, 0 failed, 89 assertions. The independent neutral session schema is checked with Ajv by the existing tests. The production session requires the source-cut binding in the trusted current publication; its separate repair is required before a real matrix run can succeed. No managed browser or new cut was launched.
