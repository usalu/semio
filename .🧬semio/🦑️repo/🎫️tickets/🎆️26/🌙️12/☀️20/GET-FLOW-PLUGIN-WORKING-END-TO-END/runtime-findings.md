# Flow Runtime Findings

The hub Flow plugin assembles the Flow artifact, editor and viewer using `PluginBuilder`, activates on the artifact kind, and requests artifact write access. Its existing fixture-driven surface tests cover factory assembly, ownership closure, viewer non-mutation, and editor/viewer dialect agreement.

`repo show project flow` could not read the sealed project graph because its Rust partition image is missing. `repo tools exec cargo -- test -p semio-hub-flow --lib` entered the machine-capacity queue; no test result was available during this investigation. No runtime source changes were made without a reproduced failure.

Detached Flow status projected an empty evaluation despite the session owning the live evaluation publication. It now projects `eval_json()` so node faults follow the same precedence as the host projection. A JSON fixture and serde_json-based regression test exercise the error. The detached projection still has no retained extension wave; it derives pending state from the snapshot as before.

The narrow repo Cargo invocation also waited for capacity. Native Cargo was refused by the compiler ingress, which requires the repository launcher. The launcher's prescribed retry started broad generated-source producers, so it was interrupted to avoid competing with the end-to-end build. The new regression remains unexecuted.

The interactive-job fixture now assigns `evaluate`, `flowEvalTick`, and `flowEvalResolve` to the sixth factory, `FlowEvaluationJobFactory`. The Rust partition and proof-count laws and TypeScript source oracle include that factory. The focused Bun source-contract failed on the old host-factory list before the change and passed afterwards. The Rust law was not executed because of the shared Cargo capacity constraint.
