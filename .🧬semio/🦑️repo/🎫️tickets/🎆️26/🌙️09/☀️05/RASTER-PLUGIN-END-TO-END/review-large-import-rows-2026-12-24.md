# Review of the large-import series, raster-content, by reading, 2026-12-24

Versions: stage1 1662aad6, rotation 3121c421, jpeg-rows 576bdee7, rows-import 596f99f3. They apply in sequence on a copy of l3's touched files without rejects.

**Verdict: stage1 + rotation can go to a build. Do not apply `rows-import` until the blocker below is fixed.**

## Stage 1, regenerated
The three blockers of `review-large-import-stage1-…` are fixed in the text: the old header check is replaced (non-PNG/JPEG still use it), dependencies and the diagnostic `Fault` are in, the two extent codes are apart. Uncompiled.

## Blocker in rows-import: a row import never finishes closing
`foreign()` is `(by_rows.is_some() && phase == 5) || …` and `empty()` contains `!self.foreign()`. `by_rows` is never cleared and `phase` stays 5, so after `take_rows` (or `close_step` setting `row_source = None`) `png.empty()` stays `false` for good. `close_turn` then returns `png.close_step` every turn, `ingress` is never closed, `terminal_is_empty` never holds. This hits success, refusal after `begin_rows` and cancel.
Fix: keep `foreign()` for dispatch and do not use it in `empty()`; list the owners there (`jpeg`, `gif`, `bmp`, `tiff`, `webp` beside `stored`, `upright`, `row_source`). Add a close-to-empty law for the row path like the existing `png.empty()` loops.

## `release_decoder` (rotation): fine by reading
It runs only in phase 6, before the upright copy; `stored` in `foreign()` keeps dispatch and `started()` right once `jpeg` is gone; `close_demands` handles a retirement in progress. `decoded_bytes()` is 0 afterwards, but an issued `DecodeTurn` ticket is kept, so `claim(0)` still holds the place. Not verified: that the step's grant lends enough release bytes for the coefficient planes.

## Row path, rest
- `inspect_profile` runs before `begin_rows`, so the colour transform is there to take. The builder accepts the empty frame; the store takes the rows instead.
- `begin_rows` builds the decoder outside `admit_original_construction_settled`, and `close_step` drops `row_source` without paying release. Both break the accounting the other decoders keep.
- `l3-jpeg-rows.patch`'s decoder itself was not reviewed.

## Re-check: jpeg-rows 5c8f8d41, rows-import ba316fae
**Verdict: go for a build.** Stage1 and rotation are already in l3; both patches apply on it without rejects. Nothing compiled, no law run.
- The close blocker is fixed: `empty()` lists the owners, among them `row_source` and `row_file`; an untaken source gives its file to the paid retirement; the law closes both cases. Its `🚰️rows/fixture.json` is in the patch.
- `begin_rows` builds the decoder under `admit_original_construction_settled` and can be asked again if the turn did not admit it.
- Minor: `into_file` drops the decoder's tables and the colour transform unpaid; the turn that turns the source into its file quotes only depth, so the file's retirement may start a turn later (the law covers that case).
- The row decoder's own code is still not reviewed.
