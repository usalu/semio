# Frozen component source-limit preflight

The supported read-only `repo limits [--all | <path>...] [--json] [--strict]` command measures Cargo source owners using the compiler's shared Rust closure/counting machinery and reports byte, file and line pressure. It inventories the live checkout; explicit paths select their owning scopes rather than transitively expanding a Cargo dependency graph. Its `--all` roots are framework, product applications and Hub, not the exact retained source cut.

The native limits command parses `--page N` and measures a deterministic page of at most 200 crate owners; the default single page is not an exhaustive repository-wide answer. The report itself also has bounded rows. Therefore `repo limits --all --json` is a useful broad live-source warning but cannot by itself certify every selected component dependency or enumerate all violations in one invocation. Passing an exact list of closure manifests as paths would still require obtaining and preserving that list and source identity, as well as respecting pagination.

Actual component unit admission invokes `admitCargoSourceBoundariesV1` on its selected Cargo graph and source authority at `⚡️caching/🦀️cargo/📦️units/📥️descriptor/🎯️selection/🟦️.ts:48`. The native early `repo cargo` boundary selects named packages or a manifest rather than traversing all transitive units (​`🏗️build/🚧️limits/🚧️boundary/🦀️.rs:125–134`). No supported lightweight, build-free command that enumerates every violation for the exact frozen component closure was established.

No build, limits scan, source mutation or policy change was run in this audit.
