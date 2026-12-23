# Flow extension contract

Binding for every extension session. The core session owns this file; ask it when something is missing instead of editing around it.

## Who owns what
| Area | Owner |
|---|---|
| `✏️s/🔌️plugins/🌊️flow/🧩️extensions/<name>/**` and `extensions/<name>.md` in this ticket | the session of that extension |
| Everything else (engine, SDK, host, editor, renderer, catalogue, manifests of others, ticket files) | the core session |

Do not edit outside your area. If you need a change there, finish everything that does not depend on it and send the core session one message with the exact change.

## What the core provides (do not build it again)
- **Lists over single inputs.** An input with cardinality "exactly one" that receives a list will be evaluated once per item by the engine. Operators take ONE value; only declare `ChannelSpec::list` when the operator really needs the whole list.
- **Functions and iteration.** Clusters as functions, map, filter, reduce, repeat-until and recursion limits are core nodes.
- **Reading, creating and updating other artifacts** are core nodes. Operators are pure: same input, same output, no clock, no hidden randomness (take a `seed`), no files, no network.
- **Showing an error on the node.** Return `EvalError`; never panic, never pass on NaN or infinity, never return a silent placeholder.
- **The palette, search, zoom levels and node drawing.**

## How to write an operator
Use `flow_extension_sdk::immediate_operator!` and `flow_extension_sdk::authoring::{read_number, read_integer, read_text, read_boolean, read_items, number, text, boolean, list, outputs}` (source: `🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🗃️operators/✍️authoring/🦀️.rs`).

```rust
flow_extension_sdk::immediate_operator!(
    /// 📏️ Limits a number to a range.
    Clamp, |input| {
        let (value, low, high) = (read_number(input, "value")?, read_number(input, "low")?, read_number(input, "high")?);
        if low > high { return Err(EvalError::InvalidInput("low is greater than high".into())); }
        Ok(outputs([("clamped", number(value.clamp(low, high))?)]))
    }
);
```

1. Compute and check everything first, build dictionaries last. A half-built dictionary that is dropped on an error path breaks the ownership law.
2. Work that can take longer than a few milliseconds (it grows with the input) implements `Operator` with an `OperatorJob`: small steps, progress, cancellation. Pattern: `🧮️math/⏱️retained/🦀️.rs`, and brep.
3. **Ids** are `<extension>.<camelCase>`, or `<extension>.<group>.<camelCase>`. Existing ids and channel names stay as they are: saved graphs use them.
4. **Channels:** an output never has the name of an input. Always set value types (`with_value_types`), item types for lists, and a sensible default for every optional input, so that a freshly placed node already shows a result where that makes sense.
5. **Names:** `code` 1 to 2 characters, `abbreviation` up to 4, `name`, `full_name`. They are what the canvas shows at different zoom levels, so each must be readable on its own and unique among the inputs, and among the outputs, of its operator.
6. **icon:** one fitting emoji per operator (`emoji:…`), not one per extension. **group:** the palette path, e.g. `["Compare"]`. **summary:** one plain sentence, at most 80 characters.
7. **Both languages:** `🌐️translations/🔣️.json` in the extension:
   `{ "logic.select": { "name": {"en":"Select","de":"Auswählen"}, "summary": {"en":"…","de":"…"}, "channels": { "condition": {"en":"Condition","de":"Bedingung"} } } }`.
   Every operator and every channel is in it. The core reads it; a test in your extension proves that it is complete and that every text differs from its id.
8. No new runtime dependency on external crates. An external crate is allowed as a test oracle only.
9. No comments inside definitions; docstrings start with a unique emoji; no compatibility code, no unused code.

## Tests
- Shared cases in JSON (`🧪️tests/🧫️fixtures/🔣️.json`): operator, input, output or refusal text. The Rust test runs all of them through `Registry::dispatch_cold`.
- A TypeScript test computes the same cases with a third-party library or the JavaScript runtime as an independent check.
- For every operator: a normal case, an edge case (empty, zero, negative, very large, Unicode) and a refusal.
- A test that every registered operator has a case, translations, an icon, value types and unique short names.

## Building on this machine
The machine has 16 GB and a Flow build that must not starve. Therefore:
1. Write the whole extension and its tests first, read it over, then compile.
2. Compile only your own package: `sh rust-local-test.sh ext-<name> "<this ticket folder, absolute>/ext-harness/Cargo.toml" semio-s-plugin-flow-<name>` from this ticket folder (brep has its own manifest). It waits in the queue for memory by itself; do not start a second one, do not raise the parallelism, do not stop anything you did not start.
3. Exit 75, or 101 with "waits for compiler admission or memory", is a queue, not an error: run it again.
4. TypeScript: `repo test-file <file>`.
5. Do not start `repo dev`, a browser or a wasm build. The core session builds and shows everything together.

## Repository rules that are easy to miss
- Read `/Users/ueli/Documents/semio/CLAUDE.md`. No git command that changes anything, no worktree, never edit `AGENTS.md`, use `repo` for commands.
- Other machines edit the same tree through a sync: read a file right before you edit it.
- Work in ticket `26/12/20/GET-FLOW-PLUGIN-WORKING-END-TO-END`. Do not open, close or reopen tickets or goals. Logs go to `🗑️generated/`.
- A denied action stays denied: do not try it another way, report it.

## Done means
Every operator of your list works, is tested and translated, the report `extensions/<name>.md` lists operators, test counts, files touched, and what is open, and your last message says in a few lines what is finished and what is not.
