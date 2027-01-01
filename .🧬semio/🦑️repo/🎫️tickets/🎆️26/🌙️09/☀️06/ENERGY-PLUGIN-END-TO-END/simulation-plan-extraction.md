# Simulation plan extraction

The variation and event-sourced run queue form `semio-s-artifact-energy-model-simulation-plan`. Their existing Rust implementations, tests and language-neutral JSON laws are staged unchanged under `🎛️simulation-plan`; the session copies remain mounted until the coordinated integration batch. The crate depends on engine model, air exchange, locale and tool run, with `serde_json` as the existing third-party fixture reader for its unit laws.

Every staged domain file was compared byte for byte with the mounted source and both JSON fixtures parsed successfully. All staged paths are shorter than 256 characters. Native tests require workspace registration and the coordinated removal of the old session modules; their result is pending.

Repo preflight returned no result after approximately 70 seconds and was cancelled; it is not counted as a pass.

The coordinator integrated the crate and removed the originals. A scan of the energy plugin source found no references to either retired module path. The focused `repo cargo test -p semio-s-artifact-energy-model-simulation-plan --lib` did not complete; the shared MCP catalog preparation had been running over 45 minutes according to the scheduler. The request was cancelled and blocker g1-m15-700 reported. No native test pass is claimed.
