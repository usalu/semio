# 🩹 First Errors of `semio-s-artifact-procedural-3d-transforms` (tests)

Workspace `✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d/Cargo.toml`, revision `OPS1c-20261208T120747-79edd9`, checked on g1-m01 at 2026-12-08T15:08:32Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --manifest-path ✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d/Cargo.toml --jobs 1 -p semio-s-artifact-procedural-3d-editor-unit-tests -p semio-s-artifact-procedural-3d-editor-config -p semio-s-artifact-procedural-3d-mode-edit -p semio-s-artifact-procedural-3d-mode-generate -p semio-s-artifact-procedural-3d-flow-eval-tick -p semio-s-artifact-procedural-3d-node-graph-edit -p semio-s-artifact-procedural-3d-delete-selection -p semio-s-artifact-procedural-3d-set-widget-input -p semio-s-artifact-procedural-3d-scale-selection -p semio-s-artifact-procedural-3d-export-document -p semio-s-artifact-procedural-3d-import-document -p semio-s-artifact-procedural-3d-editor-commands -p semio-s-artifact-procedural-3d-rotate-selection -p semio-s-artifact-procedural-3d-add-widget -p semio-s-artifact-procedural-3d-set-contributions -p semio-s-artifact-procedural-3d-navigate-graph -p semio-s-artifact-procedural-3d-transforms -p semio-s-artifact-procedural-3d-editor-commands-2 -p semio-s-artifact-procedural-3d-editor-selection -p semio-s-artifact-procedural-3d-editor-presence -p semio-s-artifact-procedural-3d-editor-panels -p semio-s-artifact-procedural-3d-editor -p semio-s-artifact-procedural-3d-retained-source-laws -p semio-s-artifact-procedural-3d-terminology`

## Error 1 (🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🧭️transforms/📦️packages/🦀️rust/../../📥️source/🧪️laws/🦀️.rs:18)

```text
error[E0061]: this method takes 2 arguments but 1 argument was supplied
   --> 🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🧭️transforms/📦️packages/🦀️rust/../../📥️source/🧪️laws/🦀️.rs:18:220
    |
 18 | ...ed_step(cx,d,|g|state.close_original(g))?;Ok(())}));}panic!("actual gesture map did not retire")
    |                          ^^^^^^^^^^^^^^---
    |                                        ||
    |                                        |expected `usize`, found `RetainedCloneGrant`
    |                                        argument #2 of type `&mut RetainedAllocationEffect<'_>` is missing
    |
note: method defined here
   --> 🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🧭️transforms/📦️packages/🦀️rust/../../🦀️.rs:835:9
    |
835 |  pub fn close_original(&mut self,body:usize,effect:&mut semio_framework_value::RetainedAllocationEffect<'_>)->semio_framework_value...
    |         ^^^^^^^^^^^^^^           ---------- ---------------------------------------------------------------
help: provide the argument
    |
 18 -  for _ in 0..32768{if state.terminal_is_empty(){return}caller.turn(|cx|cx.with_original_retirement(|cx|{let d=state.retirement_demands(cx.retained_grant().maximum_copy_bytes)?;close_original_retained_step(cx,d,|g|state.close_original(g))?;Ok(())}));}panic!("actual gesture map did not retire")
 18 +  for _ in 0..32768{if state.terminal_is_empty(){return}caller.turn(|cx|cx.with_original_retirement(|cx|{let d=state.retirement_demands(cx.retained_grant().maximum_copy_bytes)?;close_original_retained_step(cx,d,|g|state.close_original(/* usize */, /* &mut RetainedAllocationEffect<'_> */))?;Ok(())}));}panic!("actual gesture map did not retire")
    |
```

## Error 2 (🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🧭️transforms/📦️packages/🦀️rust/../../📥️source/🧪️laws/🦀️.rs:18)

```text
error[E0308]: mismatched types
  --> 🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🧭️transforms/📦️packages/🦀️rust/../../📥️source/🧪️laws/🦀️.rs:18:214
   |
18 | ...step(cx,d,|g|state.close_original(g))?;Ok(())}));}panic!("actual gesture map did not retire")
   |                 ^^^^^^^^^^^^^^^^^^^^^^^ expected `RetainedWorkOutcome`, found `RetainedWorkPoll<RetainedCloneStep, _>`
   |
   = note: expected struct `RetainedWorkOutcome`
                found enum `RetainedWorkPoll<RetainedCloneStep, OriginalRetirementFailure>`
```

## Error 3 (🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🧭️transforms/📦️packages/🦀️rust/../../📥️source/🎯️selection/🧪️.rs:35)

```text
error[E0609]: no field `work` on type `Result<RetainedCloneProgress, JsonBorrowError>`
  --> 🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🧭️transforms/📦️packages/🦀️rust/../../📥️source/🎯️selection/🧪️.rs:35:213
   |
35 | ...sted_bytes,heap.released_bytes),(0,0));assert_eq!(turn.work,0);assert!(!turn.result.unwrap());assert_eq!(work.progress,Default::d...
   |                                                           ^^^^ unknown field
   |
   = note: available fields are: `copied_items`, `copied_bytes`, `retained_capacity_bytes`, `released_bytes`
```

## Error 4 (🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🧭️transforms/📦️packages/🦀️rust/../../📥️source/🎯️selection/🧪️.rs:35)

```text
error[E0609]: no field `result` on type `Result<RetainedCloneProgress, JsonBorrowError>`
  --> 🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🧭️transforms/📦️packages/🦀️rust/../../📥️source/🎯️selection/🧪️.rs:35:235
   |
35 | ...d_bytes),(0,0));assert_eq!(turn.work,0);assert!(!turn.result.unwrap());assert_eq!(work.progress,Default::default());
   |                                                          ^^^^^^ unknown field
   |
   = note: available fields are: `copied_items`, `copied_bytes`, `retained_capacity_bytes`, `released_bytes`
```
