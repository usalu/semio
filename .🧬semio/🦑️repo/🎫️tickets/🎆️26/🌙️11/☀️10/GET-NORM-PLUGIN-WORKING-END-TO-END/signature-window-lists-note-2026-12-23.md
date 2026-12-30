# 📜️ From fixed groups to scrolling lists: what each norm changes (23 December 2026)

For the norm sessions. Written from reading the code; nothing here was compiled or run by the author. Shared code: `🧾️panels/🖐️handcrafted-signature/📜️sections` in the app surface (`signature-window-lists.patch`, live). Working example: DIN 4108, `🖐️handcrafted/🪟️windows`.

## Why

A window body holds 128 nodes. One entry with five to nine fields costs 20 to 40 nodes, so a few entries fill the window. `render_signature_window` now counts everything. What does not fit in a **fixed group** is left out, and a row says how many are shown. In a **list**, every entry stays reachable by scrolling.

**Your calls compile as they are.** All 26 calls outside DIN 4108 were read: each passes a `Vec` that receives `SignatureGroup` values, also those that start with `Vec::new()`. Only a `Vec::new()` that never receives a group would need a type.

## Order

1. **EN 1997 footing and EN 1998 storey stack.** Each puts a whole footing or building into **one** row. If that row does not fit, the window shows "Rows shown: 0 of 1". `signature-window-long-rows.patch` (not live) keeps the first fields instead; the lists below are the real fix.
2. **EN 1991 wind and snow, EN 1997 soil profile and retaining wall, EN 1998 elements.** Up to 24 entries built at once.
3. **EN 1995, EN 1996, EN 1999.** No cap today, so a long list is built completely before it is shortened.
4. **EN 1991 floors and thermal actions, EN 1998 spectrum, DIN EN 16798, EN 1990.**

## Counts: which windows break today (23 December, 17:45)

Calculated from the live code, not run. Rules used: 128 nodes per window; a field costs 3 nodes, a number row of the Eurocode helpers 2, any other row 1; with drawings 86 nodes remain for fixed rows, without 123; a fixed group holds 32 rows; at most 384 nodes with children can exist while a window is built, across everything open, so a window can fail earlier than the last column says. Editor mode, German annex, one-line text alternative. A longer text or an open list of choices lowers the numbers.

"Rows missing" means the window says "Rows shown: … of …" and the remaining rows can not be reached there. "Fails" means the whole window returns an error.

| Norm, window, list | Own examples | 33 entries | 200 entries | Rows missing from | Fails from |
|---|---|---|---|---|---|
| EN 1990 fatigue, members with fatigue data | 0 to 1 member: whole; **`road-bridge-showcase` with 2 members: fails** | **fails** | **fails** | – | **2 members** |
| EN 1991 wind, faces | 1: whole | 6 faces drawn (cap); **11 of 12 site rows missing** | as 33 | 5 faces | – |
| EN 1995 notches | 0 to 2: whole | 24 of 199 rows | **fails** | 4 | 38 |
| EN 1995 fastener positions | 0 to 1: whole | 21 of 100 rows | **fails** | 7 | 91 |
| EN 1995 k_mod, actions | 1 to 2: whole | 23 of 33 rows | **fails** | 24 | 191 |
| EN 1996 openings | 0 to 2: whole | 24 of 166 rows | **fails** | 5 | 47 |
| EN 1996 concentrated loads | 0 to 1: whole | 22 of 199 rows | **fails** | 4 | 38 |
| EN 1999 weld runs of a member | 0 to 1: whole | **fails** | **fails** | 3 | 30 |
| EN 1999 plates of a section | 0 to 3: whole | 19 of 132 rows | **fails** | 5 | 47 |
| EN 1999 classes per plate | 3: whole | 31 of 33 rows | 31 of 200 rows | 33 | – |
| DIN EN 16798 rooms | 1: whole | 8 rooms and part of the ninth | as 33 | 9 | – |

**Why EN 1990 fails:** its own `render_groups` builds the list first and then calls `render_diagrams` with all drawings. With two or more drawings that shared gallery demands an unused node budget and returns `panel-tree.indexed-body-ledger`. Every member with fatigue data has its own drawing. The norm's long-list test does not see it, because it draws with an empty report and therefore without drawings. `render_signature_window` handles this case.

**Do not break, but keep a stated cap:** EN 1991 snow (4 roofs), floors (6), thermal sections (4), impacts (4), DIN EN 16798 verifications (4). What the window shows fits at any length.

**Already converted:** EN 1997 footing, soil profile and retaining wall; EN 1998 all three. **No growing list:** EN 1990 reliability, EN 1995 charring, EN 1996 reduction and lateral loads, EN 1997 design approach, EN 1999 alloys, DIN EN 16798 ventilation. EN 1990 actions already scroll.

## The three building blocks

**A. List whose new entry needs no start values** (`add_row`): `entries` adds the insert row itself.

Before (EN 1997 soil profile):
```rust
for (index, layer) in cx.document.layers.iter().enumerate().take(LAYER_ROWS) {
    layer_rows.push(layer_group(cx, &sig, body_key, index, layer)?);
}
layer_rows.extend(add_row(cx.controller, cx.locale, body_key, "layers", count, "Add layer", "Schicht hinzufügen")?);
let groups = vec![SignatureGroup { key: model_key, .. }, SignatureGroup { key: layers_key, title, rows: layer_rows }];
```
After:
```rust
let layers = &cx.document.layers;
let sections = vec![
    SignatureGroup { key: model_key, .. }.into(),
    SignatureSection::entries(sig, body_key, layers_key, title, layers.len(), Some(("layers".to_owned(), ("Add layer", "Schicht hinzufügen"))), |index| {
        layer_entry(cx, body_key, index, &layers[index]).build(body_key, &sig)
    }),
];
```
`layer_entry` returns a `SignatureEntry { id, title, open: index == 0, values, paths, remove }`.

**B. List whose new entry has start values** (`insert_row`, `signature_insert_row`): use `listed` with one row more while the window edits.
```rust
let total = items.len() + usize::from(controller.is_some());
SignatureSection::listed(key, title, total, move |index| {
    if index == items.len() {
        return insert_row(/* as today */)?.ok_or_else(|| ui_error("ui.node.child"));
    }
    /* the entry, see C */
})
```

**C. Entry with its own rows** (verdicts, choices, nested groups): `signature_entry` builds row `slot` only when it is shown. Count the rows first, and build only the one asked for.
```rust
signature_entry(windows, &id, title, index == 0, total, |slot| match slot { /* one row per slot */ })
```
An inner list (load cases of a footing, checks of a member) is a `signature_entry` inside that closure.

## Per window

| Norm, window | Before | After |
|---|---|---|
| EN 1997 footing | one `group_row` per footing with checks, fields, load cases and actions, `take(FOOTING_ROWS)` | `listed` over all footings; C per footing, load case and action; checks without `take(6)`; the drawings scroll by themselves, so drop the cap there too |
| EN 1997 soil profile | `take(LAYER_ROWS)` | A |
| EN 1997 retaining wall | `take(WALL_ROWS)`, checks `take(8)` | `listed` over all walls, C per wall |
| EN 1998 storey stack | one group with one `group_row` per building, `take(BUILDING_ROWS)`, `take(STOREY_ROWS)` | `listed` over all buildings, C per building and storey; row `slot` is storey `count - 1 - slot`, the remove index stays the document index |
| EN 1998 elements | one group per building, `take(MEMBER_ROWS)`, checks `take(CHECK_ROWS)` | `listed` over all buildings, C per building with its members and the insert row; `partial_row` goes |
| EN 1998 design spectrum | all buildings in one group, `take(SYSTEM_ROWS)` | site and parameters stay fixed; `listed` over all buildings, C with their systems |
| EN 1991 wind, snow, imposed | one `SignatureGroup` per face, roof or floor, `take(…_CAP)`, separate group for the insert row | site and category table stay fixed; one `listed` (B) with C per entry; `groups` needs `windows` as a parameter |
| EN 1991 thermal and accidental | rows of all sections and impacts in one group each, `take(…_CAP)` | two `listed` (B), C per section and impact |
| EN 1995 k_mod | `action_paths` of all actions in one group | `listed`, one field row per action |
| EN 1995 notches, fastener positions | rows of all entries in one group | B, `SignatureEntry` per notch or position; for notches the remove index is the index in `cutouts`, not in the filtered list |
| EN 1996 openings, concentrated loads | rows of all entries in one group | B, `SignatureEntry` per opening or load |
| EN 1999 plates, weld runs, classes | rows of all entries in one group | `listed`, C per plate and weld run; for weld runs the remove index is the index in `weld_runs` |
| DIN EN 16798 rooms | `ZONE_ROWS` over all categories, own `shortened_row` | one `listed` per category; the insert row stays a fixed group |
| DIN EN 16798 comfort chart | verifications `take(CHECK_ROWS)` | `SignatureSection::overview`, or keep the cap and use the shared `shortened_row` |
| EN 1990 actions, fatigue | own `RowGroup` and `render_groups` | `SignatureSection::listed` and `render_signature_window`; the fixed group keys stay |
| EN 1990 matrix, reliability | own tree; fixed groups only | no change |

No change needed for list reasons: EN 1995 charring, EN 1996 reduction and lateral loads, EN 1997 design approach, EN 1999 alloy picker, DIN EN 16798 ventilation. Look at them once in the running app all the same: a long set of choices is also counted now.

ISO 16757 does not use `render_signature_window`; its geometry list stops at 200 and says so.

## Take care

- **Keys:** the id of an entry is unique in the window. The key of a list differs from every entry id.
- **Text alternative:** name the first entries with `named_entries(total, "; ", ("in the list below", "in der Liste unten"), locale, |index| …)`. Above 2048 bytes a text is shortened.
- **`move` closures:** a reference bound inside `if let` must be moved into the closure, because the sections outlive that block.
- **Existing tests of the caps go with the caps.** EN 1991 expects "… of 20 shown" / "… von 20 gezeigt" in the window. Replace that by the law below; do not delete it without a substitute.

## The law

Each norm calls it once in its editor's `handcrafted` test, as DIN 4108 does (`every_entry_of_every_list_is_reached_inside_the_node_budget`):
```rust
let lists = [SignatureList { role: "soil-profile", path: "layers", list: "{body}.layers", entry: "{body}.layer." }];
assert_eq!(signature_window_findings(&document, &windows, &lists), Vec::<String>::new());
```
It draws every list with 0, 1, 33 and 200 entries, as editor and read-only app, counts the nodes and looks for every entry. The document list at `path` needs at least one entry with an `id`. A list inside an entry is given by its window path: the keys of the enclosing lists and entries before it, joined by `TREE_WINDOW_PATH_SEPARATOR`; the enclosing entry must start open. This needs `signature-window-long-rows.patch`.
