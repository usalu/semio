# Shared checkpoint panel linkage

The missing panel is implemented against `core.observeMountedCheckpointV1` for the currently scoped shared document. It offers an accessible status, cancellation, retry, and English/German controls; a runtime-key change aborts the old request. This is checkpoint observation, not a check-in submission. No exact previous source was found, so this is a new implementation of the available contract.

Focused Bun/JSDOM tests passed 2 tests and 10 assertions, covering missing scope, localized controls, cancellation, failure, retry and success. Draw authored linkage passed 2,384 modules and zero problems. Targeted typecheck was started through repo MCP but remains running; no mounted browser or full release check was run.
