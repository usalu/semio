# Play Dependency Readmission

Run `20261216T181123500Z-15006-bfh85s` recorded a stale scope `.` dependency generation receipt because `w:package.json` changed bytes (lines 590–591), then entered `build:dependencies` (line 608). After waiting for the dependency-store holder and verifying generation material, the command received exit 76 and restarted once (lines 1080–1087).

The build command requests readmission when `ensureBuildEnvironmentV1` reports that material was required; that path installs, verifies the published parser bootstrap receipt, closes custody, then returns true. The enclosing process converts the producer's exit 76 into an implementation restart. The log does not identify a changed Nx projection source, and its status alone does not establish such a change.

This is consistent with the intended one-time handoff following dependency material publication. It could repeat if dependency inputs continue changing or the newly published material cannot be reused; the single observed restart does not prove a persistent loop. No process or store was changed during this audit.
