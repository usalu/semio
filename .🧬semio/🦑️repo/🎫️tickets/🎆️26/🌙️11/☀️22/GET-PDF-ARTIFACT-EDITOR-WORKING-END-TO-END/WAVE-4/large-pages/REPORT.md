# W4-7: large pages

Read on the live tree; not compiled, not run. Sizes are estimates unless a constant is named. Decision and limit details: `LIMIT.md`.

## Cause
- Proved: the PDF editor announces one edit as one message of at most 262,144 bytes (`…/🏪️store/🧵️operation-wire/📤️edit/🧳️custody/🦀️.rs:47`); `📦️output/🦀️.rs:41-50` raises "operation output payload extent exhausted". Site 6265 writes the whole old and new page program for any change.
- Inferred: on the 206 KB page forward plus inverse is about 450 KB.
- Opening does not build a message and is not enough. After the reload the first action was an insert on the same page, another whole-program write (console line 70 and the sweep script). The save after reload that produced no download is not explained by this limit.
- Why the actor dies: the error is a `ValueError` from publication, not in `is_publication_refusal` (`📬️typed-operation-unit:15`); the failed turn is terminal (same policy as W4-6, different site). The attachment case (W4-5) meets the same limit for a single large operation.

## Cases on a 206 KB page (inferred)
| Case | Stored (forward + inverse) | Wave 4 as is | With patches 1 and 2 |
| --- | --- | --- | --- |
| move, resize, recolour one object | about 1 KB | works | works |
| rotate, crop, transition | under 1 KB | works | works |
| replace much text (500 hits) | about 100 KB | works | works |
| delete a few objects | size of the deleted operators | works | works |
| delete almost everything | near 240 KB | may die | works or is refused |
| undo, redo | as the edit | works if the edit did | works |
| page duplicate, page delete | the whole page, near 240 KB | may die | works if under 255 KiB, else refused |
| redaction of text | splices plus annotation removal | works | works |
| redaction of a picture | the picture | dies if large | refused if large |

## Larger pages
| Page | Small edits | Delete, duplicate, replace page |
| --- | --- | --- |
| 200 KB | work (splices) | borderline |
| 1 MB | work (splices) | refused (patch 1/2), the actor dies without them |
| 5 MB | the splice is small; whether opening, rendering and digesting such a page stays usable is unmeasured | refused |

## Patches (stack on the live tree after wave 4; both apply, both parse)
1. `1-shared-refuse-oversize-edit.patch` (shared, for Note's review): a vocabulary with an original message is bounded on the whole edit before the message is built; the refusal travels the existing `TooLarge` path, so notice `mutation.too-large` (EN/DE exists), document unchanged, actor alive. Includes one unit law for the bound.
2. `2-pdf-announce-in-batches.patch` (PDF): drops `with_original_edit_message` in both places (the store owners and the persisted receiving), so the bound is per operation. PDF 1.4 has its own receiving hook and was not changed.

## Tests
- Move and undo on a heavy page: `set-page-content` laws from the splice patch (1 MB, under 4 KB; 500 hits). No separate 206 KB law and no save step was added.
- Missing: a native law that drives a refused edit through the actor and then edits and saves again. Browser check: `sweep-large-edits.ts move` after the next build.
