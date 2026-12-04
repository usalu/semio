# Streaming Graph Source Materialization

`source.served` is a liveness marker. In the live compiler path it marks the source memo or a completed walk. The build still has to resolve imports, construct the canonical snapshot and start its immutable loader. The cold public graph attempts reached this marker before the host memory warden cancelled them. The file preparation measurements below isolate the work around it and do not attribute every service allocation to snapshot encoding.

## Owned Fixture Measurement

The fixture imports 24 independent 1 MiB JSON images under its own checkout. The existing authorizer, closure projection, snapshot serializer and SHA-256 produced a 33,559,962-byte snapshot.

| Stage | Wall time | Resident memory |
| --- | ---: | ---: |
| Bun before capture | — | 44.4 MB |
| Existing source inventory | 27.9 ms | 133.2 MB |
| Existing import projection | 5.9 ms | 183.8 MB |
| Bun base64 fields | 5.5 ms | 192.2 MB |
| Bun canonical serialization, validation and checksum | 69.9 ms | 371.2 MB |
| Bun write | 19.5 ms | 371.2 MB |
| Rust spool and checksum, separate process | 600 ms | 3.52 MB peak |
| Rust spool with optimized hash and codec | 290 ms | 3.57 MB peak |

The native timing includes process startup, a second descriptor read and SHA-256 check per source, and a flushed file write. The first native run used the linked development hash library. The fixture measures retaining the original capture and encoding separately, so the helper's RSS is not the RSS of the whole graph service. The resulting snapshot bytes and whole digest matched exactly.

## Authority and Lifetime

The existing source authorizer still owns import resolution, membership, installed tool resolution, source observations and the issued resource phase. The native launcher binds the registered `repo` executable. The live command asks that worker to re-open every admitted source, enforce the existing bounds, check physical path and descriptor identities, hash the contents, and write the canonical snapshot in bounded chunks into an exclusive private file. The loader independently verifies the same whole snapshot digest before evaluating any module. It consumes the scoped file binding before handing control to the command. The original owner retires the file after the loader and its descendants finish or the request drains after cancellation.

The compiler capture still needs its inventory and import facts. The live parent now releases the captured source buffers before starting the materializer, avoiding its previous whole-snapshot JSON/base64 allocation. Other launch modes and existing reader authorities still use the existing paths. An unavailable native worker returns control to the source owner, which recaptures current inputs before serving a snapshot.

## Verification

- The Native snapshot matched the existing Bun serializer byte-for-byte over the 24 MiB fixture.
- The isolated issued phase tested exact byte/digest equality against Bun and Node crypto, cleanup after the scoped consumer, and refusal after a source changed.
- The real `executeCapturedBuildSourceV1` ran the authenticated Bun loader with the native file source and emitted `source.materialize.native`. The old owned auxiliary path produced byte-identical stdout and the same snapshot proof digest. The entry observed no inherited file binding.
- The full staged macOS frontend served the private native worker and reproduced the complete 33,559,962-byte output. The Rust unit interrupted the materializer after it had begun streaming and verified that it retired the partial output. The issued phase test also rejected a hard-linked source.
- Fresh public `run --dry-run` through isolated physical state reported the native materializer. The first attempt reached cold Rustup provisioning and failed during streaming. Separate public tooling setup completed native materialization in 4.42 seconds before the isolated output-image creation failed. The copied-tool attempt correctly refused a receipt issued for another physical allocation. A clean direct-official retry was stopped by host memory admission before graph publication. With the existing directory adapter, the integrated public launcher confirmed completion of a 42,447,536-byte native snapshot before the genuine dependency partition refused insufficient free disk space. [Rustup provisioning investigation](isolated-rustup-provisioning.md)
- A fresh isolated backing with sufficient physical headroom cleared the dependency capacity check. The guarded public invocation completed native materialization, sealed its genuine isolated Rustup generation, reached the live graph service, and queued its single-target slice under the normal host capacity gate. The experiment cancelled after 240 seconds without a memory grant or a full-checkout dry-run result. [Physical backing retry](isolated-rustup-provisioning.md#physical-backing-retry)
