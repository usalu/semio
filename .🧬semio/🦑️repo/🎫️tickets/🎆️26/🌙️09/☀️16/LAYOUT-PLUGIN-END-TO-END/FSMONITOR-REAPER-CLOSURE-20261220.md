# Fsmonitor Reaper Closure

The signed child bundle failed because the explicit fsmonitor collector imported an absent reaper. The authored implementation was obtained read-only from fleet peer `g1-m02` through the repository gate and its SHA-256 verified. Its self-contained reaping section and the corresponding schema definitions were mounted into the existing daemon owner, preserving the local socket-based attribution. The peer's separate directory-attribution helper was not mounted because its own dependency was absent locally.

Two fail-closed corrections were made during integration: an unreadable Git status defers the group, and process age is checked again before an escalation. The neutral fixture and independent Python oracle were updated for the former. Mocked reaper tests passed six cases and 75 assertions; the separate mocked changed-age test passed three assertions. No process was terminated during verification.

The requested managed Bun command bundled the actual signed fixture child: 3,840 modules, exit zero. It emitted an unrelated duplicate `RetainedCargoOutput` schema-key warning. Temporary recovered files and bundle were removed; no full build or signed browser run was started.
