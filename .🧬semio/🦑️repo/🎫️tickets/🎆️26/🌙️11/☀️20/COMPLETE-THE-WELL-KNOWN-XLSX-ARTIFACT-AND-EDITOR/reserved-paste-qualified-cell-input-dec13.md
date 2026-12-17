# Reserved Paste Qualified Cell Input

The worksheet presence probe now returns a qualification that binds one held packet route to its exact Store snapshot lease, full revision, worksheet placement, and first physical hit or vacancy. The downstream reader checks that qualification against the current request and scoped packet before returning the original value. It preserves the numeric bits, including negative zero, and produces real XLSX value and cell shapes for fixed inputs. Text and object input carry the same qualified target into a later decoder.

The read reserves the full copy quote for the scalar and the transferable input, with separate item slots. It reserves one Work unit for the input handoff and delegates the scalar read under the remaining exact child quote. A short grant returns no input and leaves the original cell held. This candidate keeps source qualification and typed input separate from Store mutation, so an input receipt cannot be mistaken for an accepted edit.

## Verification

- `20261212T230000230Z-2008-h96hp0` compiled and executed the staged worksheet methods with the extracted coordinator and modeled framework and Store types. It covered a number, a Boolean, a blank, lexical negative zero, text selection, and object selection. An independent Python JSON parser agreed on all six results.
- Each scalar read ran with Work 8. Separate item-short and one-byte-short grants produced no input or retained progress and left the held cell borrowable. The exact combined copy grant produced two copied items and the exact quoted bytes. The fixture continued to verify the six destination presences, rejection across route restarts, and cancellation cleanup.
- The staged source digests are recorded in `🗑️generated/qualified-paste-cell/inputs.json`. This is a qualified input fixture, and has not run through the mounted Store. The text and object branches select a decoder but do not yet transfer their authored value.

## Remaining integration

The reserved paste driver needs to turn the qualification into a revision-bound insertion or replacement, finish decoding text and objects, and obtain the durable Store receipt before acknowledging the route. The current Store factory still selects cold preparation for general cell mutations. Existing retained scalar owners cover narrower shapes and cannot be enabled globally without changing expected formula and cached-value behavior.

The latest read-only fleet audit found no ready worker. The direct remote capability probe received HTTP 401, and local managed Cargo jobs stayed queued. [Capacity and fleet evidence](exact-route-capacity-fleet-audit.md).
