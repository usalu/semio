# IFC4 column depth independent review

Reviewed the current ticket-local owner, integration overlay, unit proof, and browser tests as of this review. No additional concrete release blocker was identified by static inspection. This is not a test execution or a proof of all interleavings.

- Prepare computes and validates the candidate geometry before publishing a token; commit revalidates the revision, source and candidate signature before updating the snapshot and history. Staged UI replacement is computed before commit, and stale acknowledgements close the worker. Undo and redo use the same staged path.
- Export inserts the replacement token at the original IFC solid depth span, verifying the captured original token; the browser test compares complete exported bytes through edit, undo, redo and draft restore.
- Eligibility is deliberately narrow: IFC4 direct exclusively owned rectangular column extrusion, positive dimensions, local extrusion direction +Z, one complete mesh, no void relationship, project SI metre without prefix, at most 4,096 entities and 32 simultaneously changed solids. The UI labels metres and reports unsupported geometry or units on application; it does not enumerate every bound in advance. Browser coverage exercises the fixture, German decimal input, unsupported geometry, and loaded-body undo, but does not independently establish every eligibility boundary or every possible cancellation race.
- The previously reported scan and on-demand history issues were outside this review.
