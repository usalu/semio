# Room decay CSV artifact

The registered one-way acoustic room to RFC 4180 CSV edge outputs one header and six octave-band rows. Column names state units and models; empty RT60 values indicate an undefined estimate. The projection is lossy and emits a diagnostic because the scene and history cannot be recovered. The report schema is exported as `decay-report` on the acoustic artifact.

The Rust test uses the shared browser scene fixture, invokes the actual edge, decodes its result through the CSV snapshot pack codec, checks its six bands and compares the Sabine value against the independent fixture. It also exercises the CSV text codec. Managed test execution was requested; its result must be checked before claiming a pass.

## Current export

See [the full Acoustic analysis CSV report](NATIVE-ANALYSIS-CSV.md) for the current route and its verification.
