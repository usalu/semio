# Process Release Rust authored input audit

Read-only current-worktree inspection; no Cargo or build was run. This does not establish that the sealed canonical snapshot is byte-identical to the current worktree or that compilation will succeed.

The five component manifests are 🌎️hub/🧩️compositions/🏭️process/🧩️component/📦️packages/🦀️rust/Cargo.toml and the corresponding 🧩️component/📦️packages/🦀️rust/Cargo.toml under ✏️s/🔌️plugins/🏭️process/🧩️extensions/{🧱️concrete,🔩️metal,🤖️robotic,🪵️wood}. All five declared lib roots exist. Recursively following literal manifest path entries, including development dependencies, encountered 593 manifests and 923 explicit Rust roots; none of those declared manifest paths or roots was absent.

Following literal #[path] and include!/include_str!/include_bytes! references from those roots visited 5,231 Rust files. No reproducible missing authored input was identified as an unconditional Release compilation failure. Apparent missing VCS references resolve within their nested inline-module paths. Other apparent matches include string examples and test-only references: the absent plugin builder test fixture 🧫️fixtures/app-find-targets.json and reactor memory-warning test module are test inputs, not evidence of a Release failure. Generated schema outputs were excluded from the conclusion.

This is a lexical, conservative inspection: it does not evaluate Cargo features, workspace-inherited dependencies, cfg branches, macro-expanded or computed include paths, implicit modules, or prove reachability. Some scanned test and development paths are beyond the Release graph. Recheck against the admitted snapshot before using this as evidence about that run.
