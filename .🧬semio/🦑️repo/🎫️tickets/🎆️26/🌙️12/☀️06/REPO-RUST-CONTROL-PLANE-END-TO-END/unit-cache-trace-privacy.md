# Unit Cache Trace Privacy

Opt-in unit lookup traces now carry normalized arguments, environment names and optional platform, never environment values. The shared Lookup schema uses string names; lookup history readers reject malformed or older tuple-based traces. Trace differences compare names, while existing unit-key computation and named environment digests still include values. The separate pre-existing, bounded allowlisted `values` diagnostics are unchanged.

The neutral synthetic fixture uses non-secret values and an independent Ajv schema oracle. The focused test validates redaction, rejects tuple traces at schema and reader boundaries, verifies unchanged argument projection and proves differing values still alter both the unit key and named environment digest (`20261216T135418503Z-5203-4q1e5o`). The existing trace-difference test passed (`20261216T135330936Z-4428-qcd1rl`). No actual environment values or logs were printed.
