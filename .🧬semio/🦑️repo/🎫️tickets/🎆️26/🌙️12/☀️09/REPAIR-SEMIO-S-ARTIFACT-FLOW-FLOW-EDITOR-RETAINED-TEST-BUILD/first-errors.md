# 🩹 First Errors of `semio-s-artifact-flow-flow-editor-retained` (tests)

Workspace `✏️s/🔌️plugins/🌊️flow/🗿️artifacts/🌊️flow/Cargo.toml`, revision `FX6b-20261208T063603-e9e60f`, checked on g1-m06 at 2026-12-09T05:03:21Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --manifest-path ✏️s/🔌️plugins/🌊️flow/🗿️artifacts/🌊️flow/Cargo.toml --jobs 1 -p semio-s-artifact-flow-flow-config -p semio-s-artifact-flow-flow-command-retirement-tests -p semio-s-artifact-flow-flow-editor-leaves -p semio-s-artifact-flow-flow-editor-publication -p semio-s-artifact-flow-flow-editor -p semio-s-artifact-flow-flow-unit-tests-2 -p semio-s-artifact-flow-flow-unit-tests -p semio-s-artifact-flow-flow-editor-retained -p semio-s-artifact-flow-flow-viewer -p semio-s-artifact-flow-flow-inferences -p semio-s-artifact-flow-flow-tests -p semio-s-artifact-flow-flow-schema -p semio-s-artifact-flow-flow-diff -p semio-s-artifact-flow-flow-mutations -p semio-s-artifact-flow-flow`

## Error 1 (🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧵️retained/📦️packages/🦀️rust/../../🧮️evaluation/🧪️origin.rs:18)

```text
error[E0425]: cannot find function `close_original_retained_step` in this scope
  --> 🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧵️retained/📦️packages/🦀️rust/../../🧮️evaluation/🧪️origin.rs:18:369
   |
18 | ...ant(d),&mut births,&mut releases,|cx|{close_original_retained_step(cx,d,|g|session.retire_source_step(g))?;Ok(())});},
   |                                          ^^^^^^^^^^^^^^^^^^^^^^^^^^^^ not found in this scope
   |
help: consider importing this function
   |
 2 + use semio_framework_job::close_original_retained_step;
   |
```

## Error 2 (🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧵️retained/📦️packages/🦀️rust/../../🧮️evaluation/🧪️origin.rs:20)

```text
error[E0425]: cannot find function `close_original_retained_step` in this scope
  --> 🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧵️retained/📦️packages/🦀️rust/../../🧮️evaluation/🧪️origin.rs:20:147
   |
20 | ...ant(d),&mut births,&mut releases,|cx|{close_original_retained_step(cx,d,|g|{let result=output.step(g);RetainedWorkOutcome{result,...
   |                                          ^^^^^^^^^^^^^^^^^^^^^^^^^^^^ not found in this scope
   |
help: consider importing this function
   |
 2 + use semio_framework_job::close_original_retained_step;
   |
```

## Error 3 (🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧵️retained/📦️packages/🦀️rust/../../🧮️evaluation/🧪️origin.rs:29)

```text
error[E0425]: cannot find function `close_original_retained_step` in this scope
  --> 🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧵️retained/📦️packages/🦀️rust/../../🧮️evaluation/🧪️origin.rs:29:164
   |
29 | ...(caller,grant(d),births,releases,|cx|{close_original_retained_step(cx,d,|g|{let result=close.step(g);RetainedWorkOutcome{result,w...
   |                                          ^^^^^^^^^^^^^^^^^^^^^^^^^^^^ not found in this scope
   |
help: consider importing this function
   |
 2 + use semio_framework_job::close_original_retained_step;
   |
```

## Error 4 (🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧵️retained/📦️packages/🦀️rust/../../🧮️evaluation/🧪️origin.rs:68)

```text
error[E0425]: cannot find function `close_original_retained_step` in this scope
  --> 🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧵️retained/📦️packages/🦀️rust/../../🧮️evaluation/🧪️origin.rs:68:425
   |
68 | ...ant(d),&mut births,&mut releases,|cx|{close_original_retained_step(cx,d,|g|session.retire_source_step(g))?;Ok(())});}
   |                                          ^^^^^^^^^^^^^^^^^^^^^^^^^^^^ not found in this scope
   |
help: consider importing this function
   |
 2 + use semio_framework_job::close_original_retained_step;
   |
```

## Error 5 (🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧵️retained/📦️packages/🦀️rust/../../🧮️evaluation/🧪️origin.rs:81)

```text
error[E0425]: cannot find function `close_original_retained_step` in this scope
  --> 🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧵️retained/📦️packages/🦀️rust/../../🧮️evaluation/🧪️origin.rs:81:208
   |
81 | ...ant(d),&mut births,&mut releases,|cx|{close_original_retained_step(cx,d,|g|work.close_step(g))?;Ok(())});}assert!(work.terminal_i...
   |                                          ^^^^^^^^^^^^^^^^^^^^^^^^^^^^ not found in this scope
   |
help: consider importing this function
   |
 2 + use semio_framework_job::close_original_retained_step;
   |
```

## Error 6 (🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧵️retained/📦️packages/🦀️rust/../../🧪️descriptor.rs:17)

```text
error[E0425]: cannot find function `close_original_retained_step` in this scope
  --> 🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧵️retained/📦️packages/🦀️rust/../../🧪️descriptor.rs:17:441
   |
17 | ...,|cx|cx.with_original_retirement(|cx|{close_original_retained_step(cx,d,|g|{let result=original_values.step(g);RetainedWorkOutcom...
   |                                          ^^^^^^^^^^^^^^^^^^^^^^^^^^^^ not found in this scope
   |
help: consider importing this function
   |
 2 + use semio_framework_job::close_original_retained_step;
   |
```

## Error 7 (🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧵️retained/📦️packages/🦀️rust/../../📬️resolve/🧪️envelope.rs:19)

```text
error[E0425]: cannot find function `close_original_retained_step` in this scope
  --> 🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧵️retained/📦️packages/🦀️rust/../../📬️resolve/🧪️envelope.rs:19:516
   |
19 | ...,|cx|cx.with_original_retirement(|cx|{close_original_retained_step(cx,d,|g|{let result=retained.step(g);RetainedWorkOutcome{resul...
   |                                          ^^^^^^^^^^^^^^^^^^^^^^^^^^^^ not found in this scope
   |
help: consider importing this function
   |
 2 + use semio_framework_job::close_original_retained_step;
   |
```

## Error 8 (🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧵️retained/📦️packages/🦀️rust/../../📬️resolve/🧪️envelope.rs:35)

```text
error[E0425]: cannot find function `close_original_retained_step` in this scope
  --> 🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧵️retained/📦️packages/🦀️rust/../../📬️resolve/🧪️envelope.rs:35:543
   |
35 | ...,|cx|cx.with_original_retirement(|cx|{close_original_retained_step(cx,d,|g|{let result=retained.step(g);RetainedWorkOutcome{resul...
   |                                          ^^^^^^^^^^^^^^^^^^^^^^^^^^^^ not found in this scope
   |
help: consider importing this function
   |
 2 + use semio_framework_job::close_original_retained_step;
   |
```
