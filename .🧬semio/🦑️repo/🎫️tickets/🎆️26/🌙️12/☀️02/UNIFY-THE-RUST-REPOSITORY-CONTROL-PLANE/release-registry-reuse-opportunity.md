# Registry compilation across sealed macOS releases

The registered macOS builds for 95842 and 7665 use separate target directories. Among 15 matched registry artifact observations with available files, 6 had identical SHA-256 for every emitted file, totaling 20,546,336 bytes in either directory. Both Cargo streams reported the units as freshly compiled. Other outputs, including custom build programs, differed. The comparison sampled in-progress builds. It establishes individual byte matches and does not establish a safe hit rate for the full graph.

A future shared registry compilation cache should look up a verified complete compiler invocation, including the target, host tools, crate checksum, features, environment, compiler flags, dependency hashes and build-script inputs. Publish immutable outputs under their digests, and record the precise inputs that justified each reuse. Keep first-party source path freshness isolated unless dep-info and all absolute include paths have been validated. Measure avoided compilation time and admission delay using the public release path. The current cross-target qualification already enforces a separate checked boundary for first-party code.

[Per-file observations](🗑️generated/routes/release-registry-output-comparison.json) · [Cross-target source lineage](successor-cross-target-lineage.md)
