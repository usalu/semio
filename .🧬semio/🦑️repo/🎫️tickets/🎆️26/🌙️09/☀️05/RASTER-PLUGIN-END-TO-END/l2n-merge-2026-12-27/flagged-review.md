# l2n: the 7 files with a live line newer than 25 December that is no longer there verbatim (freeze of 17:39)

| File | Live line | In l2n | Result | Basis |
|---|---|---|---|---|
| raster `✏️editor/🎭️modes/✏️edit/🦀️.rs` | `RASTER_TOOLS: [&str; 22]` | 23 entries | correct: `zoomCanvas` added, none removed | the lead compared both lists; owner a5124e75a1a686cb5 reported the zoom/tool counts |
| raster `✏️editor/🎮️commands/🚫️paint-refusal/🦀️.rs` | `NOTICES: […; 26]` | 28 | correct: the notice `raster.paint.alpha-locked` is added, none removed (the second new entry has no `raster…` literal id and is not listed by the check) | lead, list comparison |
| raster `…/🔁️wire-and-action-bridge-laws/🦀️.rs` | counts 73, 73, 106, 106 | 76, 76, 111, 111 | correct: owner a5124e75a1a686cb5 states 76 retained tools and 111 commands; not proven without a compiler | owner report |
| `⏱️trace/🧮️memory/🎚️grant/🧪️tests/grant.test.ts` | `grant(LINKED_GUEST, 1024 * MIB)` | `2048 * MIB` | correct: `grant-law-follows-1gib-on-l2n.patch` makes exactly this change; the test ran in `~/.l/raster/second`: 5 pass, 0 fail | patch and test run |
| renderer `🔸️document-transfer-ref/🟦️.tsx` | `editableFocused: controlOwnsKeyboardEvent(event)` | `appShortcutBlockedByFocusV1(event)` | correct: the new function calls `controlOwnsKeyboardEvent` for every non-printable key and the tool-key rule for printable ones, so live's behaviour is kept | lead read the function |
| renderer `🖌️Paint2dHost/✍️editing/🟦️.tsx` | `return layerPoint(active,...worldPoint(event));` | `const point=…; record pen pressure; return point;` | correct: the line is extended with l2n's pen pressure | lead read the code |
| plugin `…/👶️child-operation-unit/🦀️.rs` | `child_receiving_unit_fits`, its grant helper and two tests | gone from this file | correct: moved by `l2n-limit-splits` into `🧮️child-turn/🦀️.rs`; all of them are found there | lead searched the new crate |

None of the seven loses behaviour. The line check does not see positions, and nothing here was compiled.
