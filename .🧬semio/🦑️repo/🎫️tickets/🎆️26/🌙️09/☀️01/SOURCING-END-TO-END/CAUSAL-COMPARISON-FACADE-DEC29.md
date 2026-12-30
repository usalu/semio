# Causal comparison facade

The active causal package declared an additional nonexistent `transition-row-comparison.rs`. Its existing `component` already mounts `transition-comparison.rs` and publicly re-exports `RetainedTransitionRowComparison`; the package publicly re-exports `component::*`. Removed the redundant missing module and re-export, preserving the existing implementation and one type identity.

A source-closure check verified the remaining package-root paths exist, the component exposes the canonical type and the implementation references the root `MutationEnvelope`. Native compilation was not run.
