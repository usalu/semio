# Two failing TS tests (l3) and the live tree, 2026-12-24

Checked with bun, read-only in live.

| Test | l3 before | Live | For the landing |
| --- | --- | --- | --- |
| `…/✏️editor/🎮️commands/📥️import-png/🧪️tests/refusals.test.ts` | 19 refusals against 21 codes | 18 pass, 0 fail (live has no colour CMYK/Lab codes) | Lands with the colour work: the test reads every `Self::…` refusal of the colour module, and the CMYK/Lab German notices use the decoder's own "du" sentences |
| `…/🧬️schema/🧪️tests/🚪️asset-door/🟦️.ts` | three unlisted carriers (`content-fill`, `document-export`, `layered-export`) | the test does not exist | Nothing to fix in live |

Also l3 only: `…/⚡️host-effects/📥️document-load-effects/🟦️.ts` imported `📏️room` with one `../` too many, so the module did not load. Fixed in l3; live has no such import.

## `…/🏪️store/👷️worker/🧪️tests/🗄️folder-hub-durability/🟦️.ts` (raster-build)

- "a full disk" expected `folder-write-failed`; `folderWriteFailureCodeV1` answers `quota-exceeded` for 507 and has its own notice. The code is right, the test was wrong. Fixed in l3 (7 pass), still wrong in live.
- Live run (bun, read-only): 0 pass, 7 fail. Besides that expectation, the live harness has no `state.localOnly`, so `releaseDocumentBackboneOwnership` throws `TypeError: undefined is not an object (evaluating 'state.localOnly.has')`. The l3 copy of the test does not fail that way. The 403 lines in the output are the "lost permission" case's own expected refusals.
