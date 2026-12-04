# Actual native handler ownership

The installed build catalogue declares 33 operations and 67 subcommands. 18 operations have a native handler registered. A registration can be conditional on arguments, platform, checkout contents or a held resource. Registration alone does not establish that a specific invocation completed in Rust.

The remaining operations with no registered top-level Rust handler are `run`, `run-many`, `affected`, `exec`, `watch`, `graph`, `show`, `inputs`, `reset`, `preflight`, `dependencies`, `cargo`, `cache`, `remote-cache`, `remote-execution`. Some can delegate individual kernels or subprocesses to Rust.

The candidate records the function that actually accepted a command in the optional process profile, under `cli.native.handler`. The generated table pairs the callable with the name from the operations catalogue. It keeps existing route ordering and invokes each candidate at most once. The existing `cli.native.served` marker retains the operation name.

The unmodified installed release reproduced the missing function identity. A frozen debug candidate with SHA-256 `ed5937d46c3578342c5c53b46958314476cd7a2809e1c45c7b1a4b4f9ef06094` returned the expected three distinct handler identities for the doctor query, tools listing and a real light Bun version command. The public JSON profile passed AJV. The profile suite passed 13 tests and 114 assertions. Its separate private worker test was skipped in this invocation. Optimized installation and remeasurement are pending.

The later immutable debug build 62fabed128d02633bf2d82c4aebaeefe6aa394766f4c94e4b8e966da35e54b64 passed the entire profile suite, 14 tests and 124 assertions including the private graph worker. The managed optimized compilation began at 17:26 Berlin.

At 17:33 Berlin the optimized executable with SHA-256 c31e1f38002a710761400c0ccbdaa88404fac6f63db1a8b3219abeceef280620 passed 21 public contract tests with 441 assertions and all eight bilingual public case-plan pairs. The release installer verified the digest and activated generation aea0267af1d8b9c0e5ade2dbf94d5ebb9dc9269ca32055aa0e9ef0381f74c0e0. The installed public command returned the expected case and recorded its native handler. Warm native plans measured 19–21 ms versus 290–361 ms for the previous release. The first pair took 429 and 377 ms respectively.

The installed release also passed the real SDK catalog and asynchronous task checks. The localized CLI and MCP returned the same 33 routes. The SDK discovered 78 tools and delivered an asynchronous result. A separate SDK task invoked test_file in German for all three input paths (feature, Rust adapter, Go adapter). It returned exactly the single canonical case shown by the public CLI. Reproduce with verify-case-mcp.mjs.

## Unknown commands and native root help, 19:17 CET

The installed binary reported success for an unrecognized command followed by --help, printing an obsolete English root page in both languages. A root help request with --format md also printed that page. The source now preserves unresolved namespace operands for diagnosis, uses the localized command catalogue to describe the unknown command, and renders the canonical combined root page through both entry paths. Action operands before help retain the selected action's usage. The public regression failed against the installed release as expected. Candidate verification is queued with the integrated native build.
