# Serve Crate Recovery

Authenticated g1-m02 serve source SHA-256 `d88a1d9f0c88082cb628c4f47c62b87ee8286256d21ab03e2b14a5f85e63074f` supplies the agent-session and launcher-context imports required by the standalone crate. The newer live borrowed-root implementation was preserved. The CLI now reexports the already-declared `semio-framework-repo-cli-serve-command`, preserving both public entry points. The existing lock has the direct edge.

The standalone-root fixture failed before the repair and passed afterward (one test, 15 assertions); rustfmt parsed the serve root. A duplicate serve member in the root workspace was removed; Bun TOML independently found all 984 workspace members unique. `repo limits --strict` reports zero over and one near, at 3370 of 4000 active test lines; strict returns exit 1 for the near threshold.
