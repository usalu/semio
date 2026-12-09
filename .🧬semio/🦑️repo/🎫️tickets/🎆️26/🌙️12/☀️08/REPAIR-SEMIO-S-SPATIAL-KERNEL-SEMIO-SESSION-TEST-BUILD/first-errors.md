# 🩹 First Errors of `semio-s-spatial-kernel-semio-session` (tests)

Workspace `✏️s/Cargo.toml`, revision `OPS1c-20261208T120747-79edd9`, checked on g1-m01 at 2026-12-08T22:48:20Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --manifest-path ✏️s/Cargo.toml --jobs 1 -p semio-s-spatial-kernel-semio-invoke -p semio-s-spatial-kernel-semio-mesh-export -p semio-s-spatial-kernel-semio-session -p semio-s-spatial-kernel-semio-session-component -p semio-s-spatial-kernel-semio-operator-registration -p semio-s-fem-static -p semio-s-fem-algebra -p semio-s-fem-formulation -p semio-s-fem-model -p semio-s-fem-elements2d -p semio-s-fem-payload-turns -p semio-s-fem-sparse-subspace -p semio-s-fem-sparse -p semio-s-fem-sparse-pcg -p semio-s-fem-sparse-ldlt -p semio-s-fem-mesh -p semio-s-fem-mesh-derived -p semio-s-fem-test-support -p semio-s-fem-analyses -p semio-s-fem-analyses-model -p semio-s-fem-analyses-assembly -p semio-s-fem-elements3d -p semio-s-imperative -p semio-s-imperative-extension-sdk`

## Error 1 (🔨️modules/🌐️spatial-kernel/⚙️engine/🧠️semio/🌊️session/📦️packages/🦀️rust/../../🏗️construction/🧪️tests/🦀️.rs:11)

```text
error[E0308]: mismatched types
   --> 🔨️modules/🌐️spatial-kernel/⚙️engine/🧠️semio/🌊️session/📦️packages/🦀️rust/../../🏗️construction/🧪️tests/🦀️.rs:11:615
    |
 11 | ...t progress=capture.close_step(grant).map_err(|error|OriginalTurnFailure::debit_original(error,cx))?.progress();cx.consume_retain...
    |                       ---------- ^^^^^ expected `&mut RetainedAllocationEffect<'_>`, found `RetainedCloneGrant`
    |                       |
    |                       arguments to this method are incorrect
    |
note: method defined here
   --> 🔨️modules/🌐️spatial-kernel/⚙️engine/🧠️semio/🌊️session/📦️packages/🦀️rust/../../🧠️session-core/🦀️.rs:157:12
    |
157 |     pub fn close_step(&mut self,effect:&mut RetainedAllocationEffect<'_>)->Result<RetainedCloneStep,ValueError>{settled_step(self.c...
    |            ^^^^^^^^^^
```
