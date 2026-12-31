# WGPU worker preview diagnostics

Updated frame-worker suppression constructor for erasable syntax, checked linked-source dialect object members before use, narrowed the canvas image media type, and adjusted reload fixture batch publication and progress tuple types. Hub discovery projects an unspecified dependency version as the wildcard and uses the same wildcard for eligibility; its scope fixture now handles optional fixture fields.

The targeted repo typecheck was requested but remains queued. The linked-artifact adapter still needs its manifest application contract reconciled, and its old helper tests still reference removed exports. Those issues remain unresolved; the fixes above have not yet been validated by the canonical test runner.

## Completion and validation

The linked artifact adapter now propagates source retirement and caller cancellation to catalog and kept-document host requests. Its integration tests exercise open and kept documents and retirement through the current registered-source contract; two obsolete tests of removed private helpers were removed. The shared source declares complete AppDefinition objects while the WGPU handle contract exposes a wider manifest type; the adapter asserts that the admitted manifest is the shared source's application type. This assertion relies on upstream manifest admission and does not add runtime validation.

The focused TypeScript fallback checked eight changed sources with zero errors. Native Bun ran the reload, linked-artifact and Hub discovery suites: 36 passed, zero failed. Managed test and typecheck requests remained queued.
