# Reinstall diagnostics owner

The fleet-ready native capture failed because reinstall declared a diagnostics child absent from both the captured and live source. The authored bounded rotating-log owner and its Rust tests and neutral fixture were recovered byte-for-byte from g1-m03.

The parent had also been moved into the build-request crate without updating its installation and launcher-context imports; those now use their existing internal owners. Its manifest now declares the existing filesystem-workspace and owned-child packages. Python TOML verified the package edges, and an independent Python byte-rotation oracle passed all six neutral cases. Cargo was not run; the usual detached lock settlement must include the new edges.

The later installer exposed a production call to the existing compile_error_files parser adapter, which had been incorrectly restricted to tests. Its test-only condition was removed without altering the parser. The existing Rust fixture covers ordered distinct compiler files and replica faults; an independent Python regular expression confirmed the actual E0425 file in the captured log. No native build was run.
