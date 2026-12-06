# Sourcing host remaining dependencies

The active `wv6ff8A` `prototype-00-lean` Cargo stream had emitted 822 artifacts at this sample. The planned root is `semio_hub_sourcing_component` for `wasm32-wasip2`. Its direct `semio_hub_sourcing` dependency had yet to emit an artifact. Neither staging nor the runtime check had started.

Joining ordinary graph build units to artifacts by Cargo package ID, target name, features and target triple left 137 graph entries without a matching event. This excludes build scripts and does not distinguish profiles, so it is a dependency observation and cannot predict completion time. The longest unmatched path had 20 entries. It connected the component to the editor app and `semio_s_artifact_sourcing_curation_tests`, through curation schema and examples, then through stdio editor and stdio animation editor, schema and examples.

The tests-named curation crate supplies production API declarations, editor, IO and preview. Its actual test modules are gated. There is also an independent normal edge to examples used in production. A future ownership split should move the production implementation into a domain-named crate and verify the graph and artifact behavior. [Curation edge audit](sourcing-curation-build-edge-audit.md)
