# 🩹 First Errors of `semio-s-artifact-flow-flow-mutations` (tests)

Workspace `✏️s/🔌️plugins/🌊️flow/🗿️artifacts/🌊️flow/Cargo.toml`, revision `tree-20261213T0000`, checked on g1-server at 2026-12-13T11:29:30Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --manifest-path ✏️s/🔌️plugins/🌊️flow/🗿️artifacts/🌊️flow/Cargo.toml --jobs 4 -p semio-s-artifact-flow-flow-config -p semio-s-artifact-flow-flow-command-retirement-tests -p semio-s-artifact-flow-flow-editor-leaves -p semio-s-artifact-flow-flow-editor-publication -p semio-s-artifact-flow-flow-editor -p semio-s-artifact-flow-flow-unit-tests-2 -p semio-s-artifact-flow-flow-unit-tests -p semio-s-artifact-flow-flow-editor-retained -p semio-s-artifact-flow-flow-viewer -p semio-s-artifact-flow-flow-inferences -p semio-s-artifact-flow-flow-tests -p semio-s-artifact-flow-flow-schema -p semio-s-artifact-flow-flow-diff -p semio-s-artifact-flow-flow-mutations -p semio-s-artifact-flow-flow`

## Error 1 (🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/📦️packages/🦀️rust/././../../../../✏️editor/🖥️host/🦀️.rs:66)

```text
error[E0061]: this function takes 4 arguments but 3 arguments were supplied
  --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/📦️packages/🦀️rust/././../../../../✏️editor/🖥️host/🦀️.rs:66:11
   |
66 |     match flow_host_with_session(live, session, cold_grant()) {
   |           ^^^^^^^^^^^^^^^^^^^^^^----------------------------- argument #4 of type `&semio_framework_job::StepContext<'_>` is missing
   |
note: function defined here
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🖥️host/🎞️session/📦️packages/🦀️rust/../../../🚦️eval-status/🦀️.rs:41:8
   |
41 | pub fn flow_host_with_session(snapshot: FlowHostSnapshot, session: &FlowEvalSession, grant: RetainedCloneGrant, cx: &semio_framework...
   |        ^^^^^^^^^^^^^^^^^^^^^^
help: provide the argument
   |
66 |     match flow_host_with_session(live, session, cold_grant(), /* &semio_framework_job::StepContext<'_> */) {
   |                                                             +++++++++++++++++++++++++++++++++++++++++++++
```

## Error 2 (🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/📦️packages/🦀️rust/././../../../../✏️editor/🖥️host/🦀️.rs:66)

```text
error[E0061]: this function takes 4 arguments but 3 arguments were supplied
  --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/📦️packages/🦀️rust/././../../../../✏️editor/🖥️host/🦀️.rs:66:11
   |
66 |     match flow_host_with_session(live, session, cold_grant()) {
   |           ^^^^^^^^^^^^^^^^^^^^^^----------------------------- argument #4 of type `&semio_framework_job::StepContext<'_>` is missing
   |
note: function defined here
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🖥️host/🎞️session/📦️packages/🦀️rust/../../../🚦️eval-status/🦀️.rs:41:8
   |
41 | pub fn flow_host_with_session(snapshot: FlowHostSnapshot, session: &FlowEvalSession, grant: RetainedCloneGrant, cx: &semio_framework...
   |        ^^^^^^^^^^^^^^^^^^^^^^
help: provide the argument
   |
66 |     match flow_host_with_session(live, session, cold_grant(), /* &semio_framework_job::StepContext<'_> */) {
   |                                                             +++++++++++++++++++++++++++++++++++++++++++++
```
