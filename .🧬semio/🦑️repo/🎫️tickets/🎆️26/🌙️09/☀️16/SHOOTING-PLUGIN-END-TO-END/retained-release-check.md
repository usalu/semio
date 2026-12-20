# Retained release check

The installer failed before Cargo because the closed retained-check schema did not admit the release profile already supplied by both release callers. The retained selector also omitted Cargo’s release flag.

The schema now requires the release profile, and the selector runs the locked library and binary check with --release. The relay checks that the admitted command retains --release and rejects conflicting profile selectors. The repository compiler mode is set to release. The unused extra cut argument was removed; the retained-check owner itself holds and verifies the exact snapshot and digest throughout the check.

The neutral selection fixture passes 26 assertions, including independent Ajv schema validation and rejection of an unknown profile. The installer and managed Cargo were not rerun.

The next installer reached the execution gate and exposed a mismatch: the authenticated profile renderer converts --release into --profile release. The retained gate now checks exactly one equivalent release selector, preserving locked, library, binary, physical manifest and configuration requirements. A focused test sends the real renderer output through the exact gate and checks neutral accepted and rejected cases with Ajv. The expanded suite passed two tests and 41 assertions; the installer was not rerun.

The next real retained check exposed deferred build-script generated includes. The check now selects Cargo JSON events, carries the existing same-package-only generated input map, and verifies compiler dep-info, build-script output directories, checksums and source bounds before returning success. The source admission suite passed 14 tests and the compiler-witness positive and mismatch test passed. A separate existing physical-byte test failed because its German expected text omits a remedy appended by the current renderer. The managed installer was not rerun.

The installer for cut 197671bd1154 reached Cargo and failed with exit 101. Its immutable-cut task log retained only the wrapper failure, and the available managed run logs, local task logs, bootstrap log and compiler telemetry contained no compiler-message diagnostic for that cut. A subsequent managed run must retain the actual compiler-message stream to identify the source failure.
