# 📝️ view-schema: hand edits of the JSON files (for the four helpers)

Edit only the copies listed in your share, one file at a time, with the Edit tool. Never write a script, `sed` or `jq` substitution over them (CLAUDE.md). Do not touch the live repo.

- Shares: `/private/tmp/claude-501/s/457471026036/scratchpad/scene-cache/shares/1.txt` … `4.txt` (absolute paths of the copies, 261 files; all files of one mutation case are in one share).
- Keep the existing formatting (2-space pretty printing, key order, trailing newline or its absence). Change nothing else. Each file must stay valid JSON.
- A file may contain several records and both kinds of edit; read it whole (the large sqlite fixtures in parts) before reporting it done.

## Edit A: the host of an annotation

**How to recognise:** an object that has `"storey"` **and** `"style"`, and belongs to one of the four annotation kinds:

| kind | other keys | appears under |
| --- | --- | --- |
| dimension | `anchors`, `angle`, `offset`, `name` | `dimensions.<id>`, `"dimension": {…}` |
| tag | `element`, `category`, `offset` | `tags.<id>`, `"tag": {…}` |
| text note | `position`, `text`, `rotation` | `text_notes.<id>`, `"text_note": {…}` |
| leader | `anchor`, `offset`, `text` | `leaders.<id>`, `"leader": {…}` |

It occurs in snapshots, mutation payloads and diffs (also inside `Created`/removed entries). Replace the `storey` member **in place** (same position among the keys).

Before:
```json
    "storey": "st-ground",
```
After:
```json
    "on": {
      "Storey": {
        "storey": "st-ground"
      }
    },
```
(indentation relative to the record). The id is copied as it is, also a missing one in a refusal case (`"storey": "st-nowhere"` stays `st-nowhere` inside `on`).

**Do NOT change** `storey` of anything else: walls, slabs, columns, openings, spaces, components, views, schedules, rules, selectors and every other element keep it. An annotation is recognised by the table above, never by the key alone. No existing data needs a view host (`{"View": {"view": …}}`).

## Edit B: the refused path of four outcome files

`🎯️outcome/🔣️.json` of `↔️create-dimension/❌️storey-missing`, `🔖️create-tag/❌️storey-missing`, `🗒️create-text-note/❌️storey-missing`, `↗️create-leader/❌️storey-missing`:

Before `"path": ["dimension", "storey"]`, after `"path": ["dimension", "on"]` (likewise `tag`, `text_note`, `leader`). Only the second element changes. Other outcome paths stay.

## Edit C: annotation style sizes, metres to millimetres on paper (times 10)

**Rule for the unit:** before this change the four sizes were metres of model space, whatever `unit` says. `unit` only formats the printed value of a dimension. So every style is multiplied by 10 (metres at 1:100 to millimetres on paper), also styles whose unit is `Millimetre` or `Centimetre`.

**How to recognise:** the members `text_height`, `mark_size`, `gap`, `overshoot` of an annotation style: full style records (`annotation_styles.<id>`, `"annotation_style": {…}`), the `setAnnotationStyle` mutation payload and the style patch in a diff (which may hold only `text_height`).

Before:
```json
      "text_height": 0.25,
      "mark_size": 0.15,
      "gap": 0.1,
      "overshoot": 0.2
```
After:
```json
      "text_height": 2.5,
      "mark_size": 1.5,
      "gap": 1,
      "overshoot": 2
```
Values that occur: `0.25→2.5`, `0.4→4`, `0.2→2`, `0.15→1.5`, `0.1→1`, `0.35→3.5`, `1→10` (the all-ones styles of the sqlite fixtures), `0→0`, `-0.1→-1` (the refusal cases stay refusals). Write whole numbers without a decimal point, as the files do.

**Do NOT multiply** anything else: `offset` (metres in the model for dimensions, tags and leaders), note `position`, `rotation`, `angle`, `lock`, `precision`, view and viewport `scale`, crop, any inferred or expected value (measures, totals, coordinates, text heights of derived linework), or sizes of other types (frames, profiles, layers).

## Nothing else

- No default can be removed and no view becomes a detail view (`detail_of` is absent in all existing data).
- No file needs a `Markers` category.

## Report per share

List the files you changed, the files you read and left unchanged (with the reason), and anything that fits none of the rules above (do not guess; leave it and report it).

## Not in the shares (scene-cache edits these)

`🖼️assets/{🏡️house,🏢️office}/{📸️snapshot.json,🗣️.dsl.semio}` and `🧪️tests/🏙️mutate-model-1-any/🥒️.feature`.
