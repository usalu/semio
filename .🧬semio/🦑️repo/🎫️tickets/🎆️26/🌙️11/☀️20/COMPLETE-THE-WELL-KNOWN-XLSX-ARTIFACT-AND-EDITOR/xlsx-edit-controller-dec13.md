# XLSX Mixed Paste Controller

December 13, 2026, 20:36 CET.

The staged controller drives occupied and vacant cells through one ordered placement cursor and one worksheet scheduler. It preserves the exact next edit across existing-row, authored-row and empty-row boundaries. It waits for the corresponding cell or row retirement before reusing its storage and exposes the frozen worksheet only after the original tail and final sheet merge settle.

Each paid edit first reissues the original worksheet references. The controller checks them against the group, draft, snapshot, root and sheet identities established at startup. Underfunded work leaves the scheduler untouched. An incorrect sheet reissue refuses the edit and preserves the receipt from the original projection. Startup now records when the worksheet has opened, so a later startup quote cannot reopen it during a row merge or after the private copy closes.

## Verification

- 22 modeled Rust tests passed in repository run `20261213T193604089Z-73228-pg2mu9`. The real staged controller, scheduler and row and sheet boundaries performed the mixed transition. The fixture models the placement cursor, scalar producers, original projection and some retirement owners. It asserts exact retirement selection, zero-grant stability, refusal of a substituted sheet and eventual freeze. lxml and openpyxl independently confirmed five frozen worksheets, including the mixed result.
- 11 startup and copy tests passed in run `20261213T193438431Z-72015-4j7n8h`, including startup quote after retirement and wrong-group refusal.
- The updated component implementations separately passed 11 vacancy and 14 occupied tests in run `20261213T193621793Z-73434-c1tami`, with lxml and openpyxl checking typed output and surrounding XML.
- A parallel candidate extends previous plain inline cells, with bounded equality comparison, space preservation and explicit rich-text refusal. It passed 14 modeled tests. Its OOXML escape handling still needs an independent reader for decoded logical values. See [the inline cell evidence](🗑️generated/store-array-occupied-inline-plain/README.md).

## Remaining release work

The live editor command enters the retained editor job, but the live Store still chooses the cold mutation factory for array replacement and replay. The controller is staged in the ticket. An integrated run with the actual allocator, native original retirement and both author lanes remains pending. The controller exposes the retirement owners, while the concrete Store preparation must drive their native close and pending recovery paths. The verified worksheet result must still go through publication, inverse, no-op history and the mounted paste, undo, redo, save and independent reopen test before timing or release claims.

The freshest fleet probe reported zero ready workers, and the remote endpoint returned Unauthorized. The snapshot build path publishes declared outputs back to the shared tree, and the repo tooling offered no isolated staged-source input. The staging work preserved live source and recovery data. See [the prior XLSX progress and development-speed assessment](xlsx-vacant-preparation-dec13.md).
