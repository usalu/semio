# Stage overlay directory cloning

The Stage overlay’s cold clone now uses the same Rust directory-copy worker as snapshot lanes on macOS. The shared bridge checks the native response, refuses a concurrently occupied destination and propagates cancellation. The existing OS copy remains available when the native actor declines. Linux and Windows retain their existing copy paths.

Before the change the Stage bridge test reached the system copy and never invoked the instrumented native worker. Afterward the maintained physical corpus passed eight tests with 56 assertions, including the independent Python filesystem oracle, permission bits, links, cancellation and fallback.

Six alternating copies of the sealed 2e graph domain through the actual Stage overlay entrypoint measured a median of 2,051 ms with the OS copy and 1,069 ms with Rust. Python independently inspected all 2,545 entries for names, kinds, permission bits, link targets and file contents. All six copies had the same digest. The measurement covers cloning one real tree, and does not measure total Stage latency. Public Stage also spends time preparing the checkout and resolving Cargo inputs.

[Physical bridge tests](🗑️generated/routes/land-native-clone-green.log) · [Paired measurement](🗑️generated/routes/land-native-clone-matched.log) · [Materials](🗑️generated/routes/land-native-directory-clone-materials.json)

The managed four-root TypeScript check passed with exit 0.
