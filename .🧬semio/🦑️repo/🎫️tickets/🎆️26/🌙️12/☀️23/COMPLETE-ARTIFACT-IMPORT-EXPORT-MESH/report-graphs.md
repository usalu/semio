# Report: graphs (dag, flow, reasoning, trinity)

State at pause, 2026-12-23. **Nothing below has been compiled or tested by me.** One `repo test-rust` run for dag was started before the pause and ended `cancelled` while still compiling framework crates, so it says nothing about these edits. `mathematical`, `imperative`, `vcs` moved to the `logic` agent (`handover-logic.md`).

## Registered (uncompiled)

| Edge | Declared fidelity | Where | Test |
|---|---|---|---|
| dag -> semio graph | Exact | `serializer_entry`, dag `🚪️io/🦀️.rs` | written, not run |
| semio graph -> dag | Exact | `deserializer_entry_composed`; refuses cycle (`dag.cycle: a -> b -> c -> a`), duplicate id, dangling edge | written, not run |
| semio graph -> wires | Exact | `deserializer_entry_composed` | none |
| semio flow -> flow | Semantic | `deserializer_entry_composed`; unknown kinds become unresolved neurons with `flow.unresolved-operator` | none |
| semio graph -> flow | Lossy | `deserializer_entry_composed`; diagnostics for dropped ports, extents, edge labels and properties, stringified params | none |

Flow rows are added with `.io_entries(flow_hub_io_entries())` in the flow artifact `declaration()`; whether `try_build` accepts them there is unverified.

Declared fidelities without a passing test are claims only (contract: lower them or prove them).

## Other edits needed by those rows

- dag: new `dag_content_handle(graph)` in `✏️editor/🎚️config/🚪️io`, `dag_content_child_handle` now uses it.
- flow: `ArtifactNativeSnapshot for FlowSnapshot` added (`🚪️io/💾️binary/📸️snapshot`), dependency `semio-framework-value-native-owned` in the flow schema crate; `semio-graph`, `value-model` and `semio-framework-value` dependencies in the flow artifact workspace and crate. `Cargo.lock` not regenerated.
- TypeScript mirrors of dag and wires rewritten to match the Rust rows (both listed formats that Rust no longer has). Not type-checked.

## Commands to run

```
repo test-rust -- 'semio-s-artifact-dag-dag::tests::a_hub_graph_survives_the_dag_with_identity_ports_direction_and_attributes' 'semio-s-artifact-dag-dag::tests::a_cycle_is_refused_and_named'
repo cargo --store=shared --configuration=prototype -- check -p semio-s-artifact-reasoning-wires-schema
repo cargo --store=shared --configuration=prototype -- check -p semio-s-artifact-flow-flow
```

The two `check` commands are not verified as spelled (each artifact is its own workspace; run them from its folder if the package is not found).

## Open

- Exports: wires -> graph not written. flow -> graph conversion is written (`graph_of_flow_content`, mounted, unused) but has no `Serializer`; flow -> semio flow not written. So wires and flow are import only.
- jack: no edge. `JackSnapshot` has no `ArtifactNativeSnapshot`, which both constructors require. The allowed edit of `✏️s/🧑‍💻dev/🔱️trinity/🪆️graph/🚪️io/🦀️.rs` was **not made**. That composition has a single row list (`entries()`, reached through `io_entries()`).
- rewriting: no edge, dead converters neither registered nor deleted. `RewritingSnapshot` also lacks `ArtifactNativeSnapshot`. Its json/txt leaves carry only the parent, so registering them would lose the composed working graph.
- wires and flow tests, third-party oracle tests, parity fixtures, committed descriptors: not done.

## Friction

The semio graph and flow hub snapshots do not implement `ArtifactNativeSnapshot`, so `ComposedMember::encode` cannot pack them; the rows build `ComposedMember` with `encode_pack` directly.
