# ✅️ Acceptance run of what l3 adds over l2n

Run after `site-acceptance-2026-12-24.md` (which still applies). Names, keys and limits are read from l3's source and the feature notes; **no expectation here has been observed**, and most of l3 has never been compiled. Note per row: pass, fail (what happened), or not there. Note every console error.

Auto: **A** scripted pointer and keys, canvas or downloaded bytes read back; **P** partly (a person judges the look); **M** needs another program, device or client.

Test files: PNG 2000², JPEG 4000×3000 (12 MP), PNG 4096×4096 (16.7 MP), 8688×5792 JPEG (50 MP); a layered PSD with a group, a mask, a clipped layer and a Screen layer; an `.ora` with three layers; a PNG with an embedded Display-P3 profile and text chunks; a 16-bit PNG.

## Tiles and large images
| # | Input, action | Expected | Auto |
| --- | --- | --- | --- |
| 1 | Import the 12 MP JPEG | One layer 4000×3000; progress moves; "Changes are applied after the import" text visible; no crash | A |
| 2 | Import the 4096² PNG | Imports (16,777,216 px is the limit) | A |
| 3 | Import the 50 MP JPEG | Refused within 1 s with "Images above 16,777,216 pixels … Scale the image down" (EN/DE); document unchanged. A file over 16 MiB is refused at the picker | A |
| 4 | Paint on the 12 MP layer, export PNG | Exported size 4000×3000; stroke pixels present; untouched corners equal the source | A |
| 5 | Add a second 12 MP image, reload | Both layers return (old limit was about 9 MP per document); picture identical by export before and after | A |
| 6 | Zoom 100 %, pan across the 12 MP image | No blank areas after 1 s at any position | P |

## Large images, once `design-large-images-limit-2026-12-24.md` is built (until then rows 2–3 hold and these are expected to fail)
| # | Input, action | Expected | Auto |
| --- | --- | --- | --- |
| L1 | Import a 24 MP (6000×4000) baseline JPEG | Layer 6000×4000; progress moving; tab stays usable | A |
| L2 | Import a 50 MP (8688×5792) baseline JPEG of about 20 MB | Imports; canvas 8688×5792; export PNG has that size and matches the source (≤ 2 per channel) | A |
| L3 | The same as progressive 4:4:4 | Imports, or is refused from the header within 1 s with needed and available memory; never a crash | A |
| L4 | 24 MP and 50 MP JPEG with EXIF orientation 6 | Portrait, upright, same pixels as the reference | A |
| L5 | 50 MP PNG, non-interlaced; then interlaced | First imports; second imports or is refused with a reason | A |
| L6 | Import 50 MP, paint, undo, save, reload | All work; picture identical after reload | A |
| L7 | Import 50 MP three times in a row | Each imports or is refused readably; tab memory stops growing; no reload needed | A |
| L8 | Cancel a 50 MP import half way | Stops ≤ 1 s; no layer; a next import works | A |
| L9 | A 100 MP image | Refused from the header with the limit in the message | A |

## PSD and OpenRaster
| # | Input, action | Expected | Auto |
| --- | --- | --- | --- |
| 7 | Import the PSD | Same layer names, order, group, mask, clipping, blend mode; flat export differs from Photoshop's composite by ≤ 2 per channel | P |
| 8 | Import a PSD with a text or smart-object layer | Loads; each loss listed in a readable notice, no raw code | P |
| 9 | Export PSD of that document, import it again | Same layers and pixels (≤ 1 per channel) | A |
| 10 | Export PSD, open in another editor | Opens, layers present | M |
| 11 | Import `.ora`; Export OpenRaster; import again | Same layers, names, offsets, opacity, blend | A |

## Editing features
| # | Input, action | Expected | Auto |
| --- | --- | --- | --- |
| 12 | Content fill: select a 100×100 object on a textured photo, "Fill from Surroundings" | Preview with progress; Apply replaces only selected pixels; outside byte-identical; one undo restores exactly; Discard changes nothing | A |
| 13 | Cancel content fill while it runs | Stops within 1 s; document unchanged | A |
| 14 | Pen (P; an earlier patch bound Shift+P: note which works): click 3 corners, click the first point, Enter | Closed triangle becomes a selection with those corners ±1 px | A |
| 15 | Pen: F (fill) and K (stroke) on a path; Esc on an open path | Filled / outlined in the current colour as one undo step each; Esc drops the draft, no tool switch | A |
| 16 | View rotation: hold R, drag 30°, then paint a dot under the pointer | Picture turns, document unchanged (export identical before the dot); dot lands under the pointer | A |
| 17 | R with Shift; 0 | Steps of 15°; upright again | A |
| 18 | Smudge | Is on Shift+R (R now rotates) | A |
| 19 | Layer styles: drop shadow, inner shadow, outer glow, inner glow, bevel, colour overlay on an opaque disc | Each visibly changes; toggle off restores the export byte for byte; survives reload | A |
| 20 | Symmetry: Shift+Y to vertical mirror, one stroke left of centre | Mirrored stroke, pixel-symmetric about the axis (±1); one undo removes both | A |
| 21 | Symmetry radial 6 | Six copies 60° apart; one undo | A |
| 22 | Pattern: define from a selection, Shift+F into another selection | Tiles repeat with the source's period; outside the selection unchanged | A |
| 23 | Quick mask: Q, paint with a soft brush, Q | Red overlay while on; the result is a selection with soft edge (partial alpha when filled); one undo per stroke | A |
| 24 | Quick mask: Delete | Clears the mask; layers untouched | A |
| 25 | Shift+? and the key table | Every tool row matches the key that works; no key twice; EN and DE | P |

## Export, colour, metadata
| # | Input, action | Expected | Auto |
| --- | --- | --- | --- |
| 26 | Import the Display-P3 PNG | Notice with the profile name (converted to sRGB); colours match a colour-managed viewer | P |
| 27 | Import the 16-bit PNG | Notice that it was reduced to 8 bits | A |
| 28 | Export with each export profile offered | File carries that profile; pixel values change accordingly (compare with an external tool) | P |
| 29 | Import the PNG with text chunks, export PNG | The text entries are still there | A |
| 30 | Export SVG | Opens in a browser; renders like the canvas (≤ 2 per channel on a test with groups, mask, blend) | A |
| 31 | Export JSON, import into an empty document | Same layers and pixels | A |

## Documents, conflicts (static site)
| # | Input, action | Expected | Auto |
| --- | --- | --- | --- |
| 32 | Two documents, open the document list | Both listed with names; open either; rename persists after reload | A |
| 33 | Delete one | A confirmation names it and says it cannot be undone; Cancel keeps it; Delete removes it, also after reload; reachable by keyboard | A |
| 34 | Backup from the list, delete, import the backup | Same layers, masks, history | A |
| 35 | Delete the document that is open in a second tab | No crash in the other tab; it says what happened (not built when the port note was written) | P |
| 36 | Conflicts between people | **Not testable on the static site** (no sharing). Needs a hub build with two clients: edit the same layer while one is disconnected, reconnect: both see the same picture and a readable conflict entry for any refused edit | M |

## Speed (proposed targets, desktop; nothing measured in a browser)
| # | What | Target | Auto |
| --- | --- | --- | --- |
| S1 | Brush preview, 20 and 300 px on 2000² and 12 MP: time from pointer move to painted frame | ≤ 16 ms median, ≤ 33 ms worst; first point of a stroke ≤ 50 ms | A |
| S2 | Commit: pointer up until the held preview is replaced | ≤ 0.3 s at 1000², ≤ 1 s at 12 MP, and independent of brush size for small strokes (turns follow the area painted) | A |
| S3 | Undo / redo of one stroke | ≤ 0.2 s at 1000², ≤ 0.5 s at 12 MP | A |
| S4 | Zoom and pan frames on 12 MP with 3 layers | ≤ 33 ms | A |
| S5 | Open a saved 12 MP document: first picture / fully sharp | ≤ 2 s / ≤ 6 s | A |
| S6 | Import 12 MP JPEG until the layer shows | ≤ 10 s, progress moving at least every 0.5 s; cancel takes effect ≤ 0.5 s | A |
| S7 | 50 MP | Today: the refusal of row 3 within 1 s. Once larger images are supported: first picture ≤ 3 s, tab memory ≤ 1.5 GB | A |

Note for every speed row the machine, the browser and the measured value, not only pass or fail.
