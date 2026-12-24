# 📏️ How many bytes one BIM edit takes

Estimated on 2026-12-22 by reading the wire code and emulating the encoding in Python over the house and office snapshots. Nothing was compiled or captured from a running app; expect about +-30 %.

## What goes over the wire

- One undo step is one batch of envelopes, one per mutation. An envelope carries the forward op (`format`, tag, pack value) and `target` (the ids again). The inverse payload is **empty** on the wire, so a delete of 1,000 elements sends ids only; the full records stay in the local history.
- Each op has its own symbol table: string values are stored once per op, **map keys inline at every occurrence**. Nothing is shared between ops.
- Envelope overhead (mutation id, document id, actor, dependencies, clock, schema twice) is assumed to be 200 B. For small records this is about half of the bytes.
- Measured by emulation: a create of one placed element is 215-245 B of op and 430-460 B with its envelope (largest 880 B).

## Limits found in the code

| limit | value | applies to |
|---|---|---|
| sender cut / edit lane `Batch` | 262,144 | above it the edit lane splits into atomic parts (up to 8 MiB); the backbone sends it as a batch of its own |
| one backbone batch, hence one edit | 1,048,576 | hub accepts or refuses all |
| one envelope payload | 262,144 | one op |
| target segments / envelopes / dependencies per batch | 8,192 | ids per edit |
| `sync.edit-too-large`: one op / whole edit | 258,048 / 983,040 | **only `sync_bounded` mutations** |
| rows (forward + inverse) | 65,536 | every mutation |

The worker port limit is being checked separately (a8e41d6c5e9dc654e) and is not judged here.

## The edits

| edit (one undo step) | what is emitted | per element | total house | total office | > 256 KiB | > 983 KB |
|---|---|---|---|---|---|---|
| copy the fullest storey to one storey | one create per record | ~455 / ~430 B | 23 KB (50) | 62 KB (145) | no | no |
| the same to all other storeys (3 / 4) | the same, per storey | ~455 / ~430 B | 69 KB | 249 KB | almost (office) | no |
| array of 200 or 1,000 columns (array tool) | one `array-elements` | 0 | 0.3 KB | 0.3 KB | no | no |
| 200 columns as single creates (grid placement) | `create-column` each | 445 / 405 B | 89 KB | 81 KB | no | no |
| 1,000 columns as single creates | the same | 445 / 405 B | 445 KB | 405 KB | **yes** | no |
| paste 500 elements | one create per record | ~455 / ~435 B | 228 KB | 216 KB | almost (83-87 %) | no |
| move 1,000 elements | one `move-elements` | ~25 B (id twice) | 25 KB | 25 KB | no | no |
| delete 1,000 elements | `delete-elements` (parts) | ~25 B | 25 KB | 25 KB | no | no |
| BCF import, 200 topics | `create-issue` each | ~790 / ~805 B | 158 KB | 161 KB | no | no |
| the same with 2 comments per topic | plus `create-issue-comment` | ~362 B each | 303 KB | 306 KB | **yes** | no |
| edit a type used by 500 elements | one type setter | 0 | < 1 KB | < 1 KB | no | no |
| give 500 elements another type | one `set-*-type-of` each | ~273 B | 137 KB | 137 KB | no | no |

Rule of thumb: full creates cross 256 KiB at about 600 elements and 983 KB at about 2,200. Compact id lists reach the 8,192 id limit (~200 KB) first.

## Repeated data

- **Already compact:** copy, array, mirror, move, delete (ids plus parameters). Only `target` repeats the ids.
- **Full records:** paste, duplicate to storeys and copy to storeys (`clipboard::place` turns the clipping into one create per record). Every op repeats its keys, its storey id, its type id and the envelope. Copying to N storeys sends the whole set N times.
- **BCF:** the content is real data; only keys and envelopes repeat.
- Types, materials and family geometry are referenced by id in every mutation; none is embedded per element.

## `sync_bounded`

No BIM mutation is marked (`🧬️schema/🧬️mutations/🦀️.rs` has `#[mutations(…)]` without it). So the local store accepts an edit of any byte size and only the hub or the transport refuses it, after the edit is already recorded. `clipboard::place` and `delete-selection` pre-check with `for_gesture`, which counts rows only.

They should be marked: everything that grows with the gesture, which is all BIM mutations except ones carrying a whole imported asset. The sum is taken over marked mutations only, so the per-record creates must be included.

## Recommendation, smallest first

1. Mark the BIM mutations `sync_bounded(...)` and use `for_gesture_iter` in `clipboard::place` and in `delete-selection`. No wire change; too-large edits are refused before they are recorded, with the existing EN/DE notice. A fixture should paste 2,500 elements and expect `sync.edit-too-large`.
2. Same-document copies (copy to storeys, duplicate): one mutation `copy-elements-to-storeys { ids, storeys, prefix }`, a sibling of `copy-elements`, with ids minted from the prefix. 249 KB becomes about 3 KB and the diff is computed where it is applied. This is the everyday case that comes close to the limit.
3. Paste from the clipboard (may come from another document, so records must travel): one mutation `place-clipping { clipping, vector, targets, prefix }`. Records travel once instead of once per storey and there is one envelope: 500 elements is about 90-100 KB (today 216-228 KB). One op is capped at 258,048 B, so from about 1,300 elements it must be refused or cut into several ops.
4. BCF import: nothing for 200 topics. If comment-heavy files matter, import in edits of at most 256 KiB, each one undo step.

Not needed: new mutations for move, delete, array or type changes.

## Unverified

- Envelope overhead and real mutation id lengths; the web path (edit lane against backbone batch); what the worker port carries (ops only, or history with inverses, which for a delete of 1,000 elements would be roughly 250 KB or more).
- Elements with many properties: storey copy adds one setter op per property or classification entry, which the two snapshots barely exercise.
