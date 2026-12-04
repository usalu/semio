# Emitter Input Delta F92806

Read-only comparison of prior emitter compilation index `06100ae987935aa6092210ccf2047a30aa46444e59261e2f7cccb764b1757b8a` (origin snapshot `413565d95bed`) with captured snapshot `f92806fdedde`. Compared workspace file rows by relative path and SHA-256 with `.snapshot.rows`; inspected bounded diffs against the indexed content-addressed blobs. No build or graph operation was run.

Five changed project inputs, relative to the workspace root:

1. `🧰️framework/🛍️products/💻️os/📦️packages/🦀️rust/Cargo.toml` — mutation-testing feature enables store-engine replay-census.
2. `🧰️framework/🛍️products/💻️os/📦️packages/🦀️rust/🦀️.rs` — conditionally reexports replay census for mutation testing.
3. `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/⚙️engine/📥️lifted/🏪️store/🦀️.rs` — adds feature-gated census module and before/after calls around replay.
4. `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/⚙️engine/📦️packages/🦀️rust/Cargo.toml` — declares empty replay-census feature.
5. `🧰️framework/🛍️products/💻️os/🔨️modules/🗣️dsl/✨️derive/🗂️schema-document-index.json` — adds two schema index mappings.

Additionally, root `Cargo.toml` differs as a workspace-wide input: it adds four repo workspace members (installation, graph-verify, cas-status, and fleet-worker-report); none are removed in the bounded manifest diff. All four member manifests exist in the captured snapshot and each package appears in its captured `Cargo.lock` with dependency names matching the corresponding manifest, including dev and build dependencies. These checks do not prove the entire workspace resolves with `--locked`; they do not reveal an obvious missing lock entry for the four additions. The root topology change can invalidate the emitter independently of the five project inputs, but this inspection does not establish a lock-guard failure or its cause.

The five project diffs are consistent with unrelated feature-gated replay instrumentation and schema-index changes; no observed change by itself establishes why the active publisher retry failed. Snapshot/index comparison is bounded to indexed file rows and does not establish all newly present files or runtime behavior.
