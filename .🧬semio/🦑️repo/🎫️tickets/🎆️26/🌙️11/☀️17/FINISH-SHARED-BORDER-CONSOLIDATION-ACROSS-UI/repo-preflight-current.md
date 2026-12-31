# Playground preflight findings

The catalog adapter uses the generated registry's typed channels and refusal reasons directly. The summary emits string details and the renderer manifest checks use the typed renderer contract. The tests now exercise the lock status port and distinguish registry failures, stale entries eligible for live readmission, and refusal for an existing deployment.

Four focused catalog, gate, and lock cases completed successfully. Fourteen tests in the wider run reported passing assertions before the Bun runner hung during exit. The two changed roots passed the repository TypeScript compiler. The complete wider process exit remains unverified.
