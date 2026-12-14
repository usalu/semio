# 🩹 First Errors of `semio-s-artifact-procedural-2d-model` (tests)

Workspace `✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🌀️generation2d/Cargo.toml`, revision `tree-20261213T0000`, checked on g1-server at 2026-12-13T09:59:57Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --manifest-path ✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🌀️generation2d/Cargo.toml --jobs 4 -p semio-s-artifact-procedural-2d-editor-config -p semio-s-artifact-procedural-2d-mode-edit -p semio-s-artifact-procedural-2d-mode-generate -p semio-s-artifact-procedural-2d-node-graph-edit -p semio-s-artifact-procedural-2d-editor-commands -p semio-s-artifact-procedural-2d-editor-presence -p semio-s-artifact-procedural-2d-editor-panels -p semio-s-artifact-procedural-2d-editor -p semio-s-artifact-procedural-2d-retained-source-laws -p semio-s-artifact-procedural-2d-terminology -p semio-s-artifact-procedural-2d-retained-provisional -p semio-s-artifact-procedural-2d-editor-transient -p semio-s-artifact-procedural-2d-viewer -p semio-s-artifact-procedural-2d-examples -p semio-s-artifact-procedural-2d-io-binary -p semio-s-artifact-procedural-2d-io-text -p semio-s-artifact-procedural-generation2d-pdf-export -p semio-s-artifact-procedural-2d-io -p semio-s-artifact-procedural-2d-io-sqlite -p semio-s-artifact-procedural-2d-model -p semio-s-artifact-procedural-2d-mut-generations -p semio-s-artifact-procedural-2d-mut-document -p semio-s-artifact-procedural-2d-mutations -p semio-s-artifact-procedural-2d-mut-widgets`

## Error 1 (🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📦️packages/🦀️rust/../../🦀️.rs:96)

```text
error[E0061]: this function takes 4 arguments but 3 arguments were supplied
  --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📦️packages/🦀️rust/../../🦀️.rs:96:11
   |
96 |     match flow_host_with_session(host_snapshot.clone(), session, grant) {
   |           ^^^^^^^^^^^^^^^^^^^^^^--------------------------------------- argument #4 of type `&StepContext<'_>` is missing
   |
note: function defined here
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🖥️host/🎞️session/📦️packages/🦀️rust/../../../🚦️eval-status/🦀️.rs:41:8
   |
41 | pub fn flow_host_with_session(snapshot: FlowHostSnapshot, session: &FlowEvalSession, grant: RetainedCloneGrant, cx: &semio_framework...
   |        ^^^^^^^^^^^^^^^^^^^^^^
help: provide the argument
   |
96 |     match flow_host_with_session(host_snapshot.clone(), session, grant, /* &StepContext<'_> */) {
   |                                                                       ++++++++++++++++++++++++
```

## Error 2 (🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📦️packages/🦀️rust/../../🦀️.rs:96)

```text
error[E0061]: this function takes 4 arguments but 3 arguments were supplied
  --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📦️packages/🦀️rust/../../🦀️.rs:96:11
   |
96 |     match flow_host_with_session(host_snapshot.clone(), session, grant) {
   |           ^^^^^^^^^^^^^^^^^^^^^^--------------------------------------- argument #4 of type `&StepContext<'_>` is missing
   |
note: function defined here
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🖥️host/🎞️session/📦️packages/🦀️rust/../../../🚦️eval-status/🦀️.rs:41:8
   |
41 | pub fn flow_host_with_session(snapshot: FlowHostSnapshot, session: &FlowEvalSession, grant: RetainedCloneGrant, cx: &semio_framework...
   |        ^^^^^^^^^^^^^^^^^^^^^^
help: provide the argument
   |
96 |     match flow_host_with_session(host_snapshot.clone(), session, grant, /* &StepContext<'_> */) {
   |                                                                       ++++++++++++++++++++++++
```

## Error 3 (🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📦️packages/🦀️rust/../.././🔺️diff/🧪️tests/🔬️unit/🦀️.rs:16)

```text
error[E0782]: expected a type, found a trait
  --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📦️packages/🦀️rust/../.././🔺️diff/🧪️tests/🔬️unit/🦀️.rs:16:5
   |
16 |     MutationDiff::absorb(&mut sum, Generation2dDiff { selected_generation: Some(Generation2dSelectionChange { id: None }), ..Default...
   |     ^^^^^^^^^^^^
   |
help: you can add the `dyn` keyword if you want a trait object
   |
16 |     <dyn MutationDiff>::absorb(&mut sum, Generation2dDiff { selected_generation: Some(Generation2dSelectionChange { id: None }), ..Default::default() });
   |     ++++             +
```

## Error 4 (🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📦️packages/🦀️rust/../.././🔺️diff/🧪️tests/🔬️unit/🦀️.rs:60)

```text
error[E0782]: expected a type, found a trait
  --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📦️packages/🦀️rust/../.././🔺️diff/🧪️tests/🔬️unit/🦀️.rs:60:5
   |
60 |     MutationDiff::absorb(&mut cancelled, removed);
   |     ^^^^^^^^^^^^
   |
help: you can add the `dyn` keyword if you want a trait object
   |
60 |     <dyn MutationDiff>::absorb(&mut cancelled, removed);
   |     ++++             +
```

## Error 5 (🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📦️packages/🦀️rust/../.././🔺️diff/🧪️tests/🔬️unit/🦀️.rs:18)

```text
error[E0782]: expected a type, found a trait
  --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📦️packages/🦀️rust/../.././🔺️diff/🧪️tests/🔬️unit/🦀️.rs:18:5
   |
18 |     MutationDiff::absorb(&mut sum, incoming_diff);
   |     ^^^^^^^^^^^^
   |
help: you can add the `dyn` keyword if you want a trait object
   |
18 |     <dyn MutationDiff>::absorb(&mut sum, incoming_diff);
   |     ++++             +
```

## Error 6 (🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📦️packages/🦀️rust/../.././🔺️diff/🧪️tests/🔬️unit/🦀️.rs:66)

```text
error[E0782]: expected a type, found a trait
  --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📦️packages/🦀️rust/../.././🔺️diff/🧪️tests/🔬️unit/🦀️.rs:66:5
   |
66 |     MutationDiff::absorb(&mut replaced, bring_back.clone());
   |     ^^^^^^^^^^^^
   |
help: you can add the `dyn` keyword if you want a trait object
   |
66 |     <dyn MutationDiff>::absorb(&mut replaced, bring_back.clone());
   |     ++++             +
```

## Error 7 (🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📦️packages/🦀️rust/../.././🔺️diff/🧪️tests/🔬️unit/🦀️.rs:46)

```text
error[E0782]: expected a type, found a trait
  --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📦️packages/🦀️rust/../.././🔺️diff/🧪️tests/🔬️unit/🦀️.rs:46:45
   |
46 |     let inverse = Generation2dDiffRead::new(DiffAlgebra::inverse(&*diff, &*snapshot));
   |                                             ^^^^^^^^^^^
   |
help: you can add the `dyn` keyword if you want a trait object
   |
46 |     let inverse = Generation2dDiffRead::new(<dyn DiffAlgebra>::inverse(&*diff, &*snapshot));
   |                                             ++++            +
```

## Error 8 (🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📦️packages/🦀️rust/../.././🔺️diff/🧪️tests/🔬️unit/🦀️.rs:103)

```text
error[E0782]: expected a type, found a trait
   --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📦️packages/🦀️rust/../.././🔺️diff/🧪️tests/🔬️unit/🦀️.rs:103:5
    |
103 |     MutationDiff::absorb(&mut sum, Generation2dDiff { widgets: Some(Generation2dWidgetsDelta::relocation(&inserted.host_snapshot.wi...
    |     ^^^^^^^^^^^^
    |
help: you can add the `dyn` keyword if you want a trait object
    |
103 |     <dyn MutationDiff>::absorb(&mut sum, Generation2dDiff { widgets: Some(Generation2dWidgetsDelta::relocation(&inserted.host_snapshot.widgets, length, 0)), ..Default::default() });
    |     ++++             +
```
