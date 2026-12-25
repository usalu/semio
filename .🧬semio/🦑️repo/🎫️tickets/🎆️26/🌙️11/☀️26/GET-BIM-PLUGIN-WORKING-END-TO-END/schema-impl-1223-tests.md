# 🧫️ Schema 1223: case fixtures, `mutate-model-1-any` rows, oracle catalog, `split-wall`, `set-element-storey`

Written in `~/.frz/features1223` only. **Not compiled, no Rust test run.** `A` = `…/🏢️model/…/✳️any`.

## Done

- Per-kind cases are fixture quintets (the shared kit discovers them; leaves have no test crate of their own): an applied and a rejected case for each of the 46 new kinds, plus `delete-line-style` and `delete-foundation-type` referenced.
- The same case also listed 20 design-option, workset, support and load kinds without any row, so it could not pass: added rows and catalog entries for them, rejected cases for the 11 that had only `✅️basic`, and both cases for the 9 support and load kinds that had none.
- `🥒️.feature`: rows in both outlines; 267 kinds, matching the leaves. `🔮️oracles/🔣️.json`: catalog vectors, kinds and manifest entries.
- `split-wall`: copies the wall's foundations (`{id}-{new}`), element overrides and keynote assignment; asks the pin guard. No inverse change: `delete-wall` of the new half cascades all three.
- `set-element-storey`: moves the foundations under the element; refuses a hosted foundation on its own; asks the pin guard. New cases for both leaves (including a pinned refusal). New path dependencies: `split-wall` → `schema`, `set-element-storey` → `site-patches`.
- Removed two `set-view` cases (`hides-categories`, `duplicate-hidden`) that used the removed field `hidden`, their catalog entries, and `"hidden":[]` from the `create-view` rows.

## Checked

- All 1719 cases pass the JSON mirrors (mutation payloads of rejected cases not checked).
- The oracle adapter's `problems_of` over all cases, with standard-library stand-ins for `jsonpatch` and `deepdiff` (neither is installed; nothing was downloaded): one finding, `set-annotation-style/👍️restates-an-unchanged-field`, a fixture unchanged from `features1223-base`. `jsonschema` payload validation and the real third-party run are **not** done.
- Feature rows point at existing cases and their params equal the committed payloads.
- The two changed diff files parse with `rustfmt` (nightly-2026-07-20).
- Closure reader over the 121 crates whose manifest or sources differ from the base: none over 262,144 B / 32 files / 4000 lines, so nothing was split. Largest: `dispatch-context` 218,462 B and 3711 lines; `plan-linework` 26 files, 3605 lines. `🏭️bridge` has no lib path and was not measured.

## Open

- Compile and run the Rust kit: canonical spelling, refusal codes and paths were authored from the sources, not executed.
- `Cargo.lock` not updated.
- The other pinned-field diffs of design §3.1 were not audited here (only `split-wall` and `set-element-storey`).

Generator (idempotent): `schema-tests-1223.py`.
