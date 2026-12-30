# Retained transition comparison export

The derived store calls `semio_os_spr::causal::RetainedTransitionRowComparison`. The implementation exists in the causal replication owner, and its crate exports it through `component::*`. SPR forwards the protocol `causal` module, but the intermediate replication facade forwarded the separate payload comparison and omitted this comparison. Added the missing direct re-export in that facade; no comparison implementation or Cargo manifest changed.

Ticket-local tree-sitter test `transition-comparison-exports.test.ts` failed at the missing facade before the change (`20261229T161908573Z-15176-3qmmlv`) and passed after it (`20261229T161918602Z-17456-i0yswj`, 8 checks). The existing store regression exercises source identity and equal/unequal comparisons, but it was not run because native compiler admission is constrained. The live Cargo run was not stopped or restarted.
