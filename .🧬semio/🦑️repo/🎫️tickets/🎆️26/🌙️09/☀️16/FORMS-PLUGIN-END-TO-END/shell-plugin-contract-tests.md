# Shell plugin lifecycle contract fixtures

Broad run 20261227T142330345Z-38166-83gvvg failed the group vectors schema and prerequisite reservation test. The existing discovery fixture includes optional discovered entries but its schema rejected the property; group-entries.schema.json now references the existing retained-entry shape for it. Candidate prerequisite refusal is explicitly null in candidate-dependencies.ts and existing top-level tests and callers; the neutral test expected undefined and now checks null. No production behavior changed.

Focused managed Bun run 20261227T142447328Z-41065-s3qgi4 passed 27 tests across the group fixture, candidate neutral suite, and top-level candidate suite (78 assertions), including Ajv, SQLite, semver and graphlib checks. Initial command without ./ was rejected before execution by the tool guard 20261227T142436254Z-40693-cl3b9r.
