# Compiled input visibility

The derive emits `shows_inputs` and history edit visibility consumes it, but the schema compiler and immutable replication declaration lacked the field. The canonical mutation-input reader already supplies `inputs_show_a_row`; the compiler now computes and carries that boolean, and the compiled declaration exposes it. Refused schema compilation keeps both original errors and sets visibility true, preserving the existing conservative missing-metadata behavior.

Five neutral fixture cases cover visible, hidden-only, empty, non-object payload, and malformed JSON; the added Rust compiler test checks visibility and both result states. The independent TypeScript schema reader and a separate visibility predicate agree on all five (`20261220T171701124Z-91926-2yjhko`). The Rust test was not run and must be covered by managed compilation. Replication manifest limits pass; input compiler limits report an unrelated stale `🧰️framework/Cargo.lock` replication-retained to value-paged-text edge.

After the coordinator reconciled the unrelated framework lock edge, the focused compiler manifest `repo limits` passes.
