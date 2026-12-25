# Option scope without quantities (2026-12-23)

Not compiled, not run, not applied. `rustfmt` parses every changed `.rs` file.

## Cause
The `OptionScope` node took every `Quantity` node as parent for one field, `takeoff`. Nothing reads that field (panel: `defaults`, `worksets`; windows: `visible_in_options`). Plan, section and 3D demand `OPTIONS`, so a model with design options pulled all quantities and solids before the first picture.

## Change
- `OptionScope` has no parents and `requires` nothing; `scope_of(snapshot)` reads authored records only.
- The stored `takeoff` is gone. `OptionScope::takeoff(&quantities.elements)` sums existing quantities when somebody asks; nothing is computed ahead or twice. It has no product consumer today.
- `dependency` collects the element ids once instead of twice.

## Patches
| File | Base | dry-run on live | dry-run on `~/.frz/bim-1223e` |
| --- | --- | --- | --- |
| `option-scope-deferred-1223.patch` | live | clean | 2 hunks of `model-graph/🦀️.rs` fail |
| `option-scope-deferred-1223-frz.patch` | 1223e | `🔑️nodes/🦀️.rs` is not there | clean |

One patch cannot fit both: 1223e moved the node kinds and `requires` to `🕸️model-graph/🔑️nodes/🦀️.rs` (crate `…-graph-plan`), which live does not have. Use the `-frz` one once that crate is in live. All other hunks are the same.

## Laws
- `📈️incremental/🦀️.rs`, `mod options`: a scope demand computes `{option-scope: 1}`; visibility equals `expected` of `🧪️tests/🧫️fixtures/🧭️options/🔣️.json` (nothing read it until now); takeoff equals the sum per option; house with design options computes on plan, section and 3D demand exactly what it computes without.
- `🎯️demand/🟦️.ts`: the same visibility and per-option lists from `bun:sqlite`.
- Both fail or do not compile without the change; this was reasoned, not run.

## Not covered
The 3D demand still builds the solids of every alternative, shown or not (as for hidden storeys). Demands are per kind, not per window visibility.

## Conflicts
No file in common with `outliner-zones-deferred-1223.patch`. `edit-hash-1223` and `opening-followup-1223` also edit `📈️incremental/🦀️.rs`; this patch only appends at the end and still applies after them on a copy of the live file (one hunk of `edit-hash-1223` itself does not apply to live's current file).
