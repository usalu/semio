# 🧾️ b3: receipt for the `readScene` scene cache

`b3-scene-cache-receipt.patch`, stack B, on top of A, `99-remove-readtext` and the other B patches. Checked by reading; **nothing compiled or run**. Live sources untouched. Not yet listed in `apply-b.sh` (entry: `2d:b3-scene-cache-receipt`).

## Change
- The static `PAGED` is gone. `DrawingScenePager` (scene-pages) holds the one scene as strings of at most `DRAWING_SCENE_PAGE_BYTES`, and the component's resource owner (`DrawExtensionResources`) holds the pager. `readScene` is now an `owned_handler`; the owner has a `new()` for the test.
- Keeping a scene: `retained_capacity_bytes` covers the handle, the page table and every page, plus the answer. Replacing it: `released_bytes` is exactly the old scene.
- Component drop: `close_step` releases one page per turn, then the table. `retirement_demands` and `terminal_is_empty` include the pager.
- A scene the turn grant cannot pay for (capacity or release) is answered without being kept, so the read still progresses.
- `drawing_scene_page` stays as a read that retains nothing. `read_owned_drawing_scenes` flattens once per drawing, not once per page.
- Test: `every_scene_page_receipt_and_the_cached_scene_return_to_zero` replaces A1's payload-only test. It reads two drawings, checks one replacement, drives the owner close against the testing allocator and ends at zero.

## Limits
- With a grant below the scene size, every page flattens and serializes the whole scene again. The production extension grant was not traced.
- Building the scene still makes one transient contiguous text of up to 4 MiB, above the 64 KiB guest request ceiling (as before).

## Apply order
Stack A, then `99-remove-readtext.patch` (directly after the first green check), then stack B with b3 last. Verified with `patch -F0` in that order on a scratch copy (128 patches, then b3). It does not apply without 99.

## Review (second reader, reading only)
- No compile error or receipt defect found; the patch is unchanged.
- The hunks of stack A, `99-remove-readtext` and stack B that touch b3's files, then b3, applied with `patch -F0` on a fresh scratch copy of those files.
- Checked: `ValueError` converts into `OriginalTurnFailure` in `close_step`; the bundle's nested depth and posted-receipt check admit the page-wise release; replacement releases the old scene once and close cannot release it again (invocation is sealed); page and table receipts equal the allocations (`Vec::with_capacity` never regrows).
- The standalone test from `99-remove-readtext` (`registered_scene_capability_reads_authored_text_from_the_owned_store`) calls `readScene` through the bundle, so it now also closes a held scene. Not run.
