# 📥️ A list input takes a single value as a list of one (stack B)

Read on 23 December. Patch: `05-list-input-rule.patch` (stack C, not applied; `git apply --check` passed at 07:26, nothing compiled or run).

## The rule

A list input (a channel with collection cardinality, `list` in its value types) accepts, besides a list, one value of its element type, which counts as a list of that one value. A list into a list input stays as it is. A value whose type is not among the element types stays refused with the present message; a list input that declares no element type accepts any single value. Nothing becomes ambiguous beside broadcast, because the two rules act on disjoint inputs: broadcast (`maps_lists`) applies only to single inputs, wrapping only to collection inputs, and a mapped output already publishes `list`, so it is never wrapped.

| Source | Target input | Result |
|---|---|---|
| single `T` | single `T` | one run |
| list of `T` | single `T` | one run per item (broadcast) |
| single `T` | list of `T` | list of one (new) |
| list of `T` | list of `T` | unchanged |
| single `U` | list of `T` | refused |
| list of `U` | list of `T` | refused |
| single `T` | variadic `*` slot | one slot, as today |

## Where it changes

| Step | Place | Change | Size |
|---|---|---|---|
| Port publication | `channel_spec_value_type` for input ports (`🏷️widget-labels-and-io-ports`) | a collection input publishes `list` followed by its element types | small; connect by keyboard, mouse and drop, the board engine and `graph-core` all read `valueType` |
| Any-element list | `port_value_types_compatible`, board `port_value_types_compatible`, `portValueTypesCompatible` | a target of exactly `list` accepts any source | small, with the `🔌️port-types` fixture |
| Contributions | `Registry::channel_compatible` | a collection input also accepts an output of one of its `item_types` | small |
| Evaluation, direct | `inject_channel_defaults` | wrap a non-list, non-null value of a collection channel | small |
| Evaluation, retained | `⏱️evaluation`, a phase between 36 (variadic slots done) and 37 (input validation) | replace such a value by `{ $schema: list, 0: value }` through the retained entry writer, under grants | the real work |

Without the last row a wire would connect and then fail with "expects a list dictionary", so none of the others may be applied alone. Load of a document needs nothing of its own: it evaluates through the same step.

## To settle while writing it

- Several wires into one list input: confirm what the engine assembles today for a non-variadic channel with more than one synapse before promising their order.
- Cases for the fixture: two shapes into a group, one solid into union-all, a number into a number list, a text into a number list (refused), undo of the connection. No message text changes.

## Open after the patch

- `cx.should_yield()` reads the clock through `ClockStride` (`🧵️job/⏱️context/📒️ledger`), so after a phase of tiny steps a deadline can be seen up to one stride of heavy steps late; only `consume_fuel(units)` shortens it. For the job module's owner.
