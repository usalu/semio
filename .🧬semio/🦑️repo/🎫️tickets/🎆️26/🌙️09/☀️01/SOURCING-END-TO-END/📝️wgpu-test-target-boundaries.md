# WGPU Test Target Boundaries

The shell camera ownership tests and mailbox raster/asset-probe tests now have independent integration-test targets in their existing packages. Shared test fixtures and source readers remain beside the original tests. Test bodies and fixture paths are unchanged.

The production source parser audit with `--all-targets` checked 294 packages and returned no failures. `repo test-file --dry-run` selected the existing packages and the `camera-ownership` and `raster-asset-probe` targets; both original roots still select their package libraries.

Compilation and execution were not run: native toolchain provisioning remains blocked and the current renderer builds occupy capacity. The parser audit and dry-run routing do not establish that the new compiler scopes compile; they require a subsequent native test run.
