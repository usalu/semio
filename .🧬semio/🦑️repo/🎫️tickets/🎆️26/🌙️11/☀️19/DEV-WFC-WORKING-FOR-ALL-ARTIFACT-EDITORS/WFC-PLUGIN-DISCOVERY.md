# WFC Plugin Discovery

The WFC plugin owns five artifact editors and shares the fuel-bounded engine. The prior `InteractiveJobCloseStep` scope issue appears resolved: the engine job root imports the type and both implementation modules import their parent scope. The Hub owns the WFC composition. The plugin’s root Cargo workspace owns the shared engine, and each artifact has a separate workspace. `repo show projects` could not read a sealed graph. A grid3d unit test was requested through `repo test-file`; it was waiting on machine capacity at discovery time.

The grid3d unit test remained pending without output for over two minutes and was cancelled; this is not a test result. No Rust source was modified.

## Bitmap Package Test

The bitmap SQLite suite was independently routed without a built package, while its self-reference test required the package runner’s built and bound `dist` artifact. Moved that assertion into a package-only suite registered with the TypeScript package runner, which builds and retains the artifact before running its suites. The standalone SQLite suite now passes 7 tests and 190 assertions. The package build was cancelled after waiting over one minute for the graph worker’s 2 GiB capacity grant, so the moved package-only assertion has not been rerun.

An isolated package containing the authored manifest and a Bun-bundled bitmap entry exposed a second issue: `Bun.resolveSync` treats its origin as a file, so the former directory origin fails even when `dist` exists. The relocated test now supplies the package manifest as its origin. The exact independent-process assertion passed against the isolated package. The isolated generated package was removed. The graph-free native-step envelope files are absent, so the registered package runner itself remains unverified.
