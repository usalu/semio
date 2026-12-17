# Wand Merge Contours and Exact Clip

Run `20261213T195901269Z-17365-qzt432` passed the independent import and Bucket pixel checks before timing out in the old merge observer. That observer sampled alpha at interior seed positions, where the outline is transparent. It also chose the first occurrence of a color that appears in two disconnected strips.

The corrected passive browser observer identified the 32 × 32 source rectangle from the three actual screenshot colors, chose explicit left and right seeds, and counted black and white outline pixels in separated regions. The headed normal React run `20261213T200308616Z-20793-zi5kqc` on 6194 exited zero. Replace showed only the left outline, Shift added the right outline, Alt removed it, Shift restored both, and Shift+Alt left only the right outline. Deselect cleared both regions. The right seed matched the disconnected right strip despite the same source color occurring near the left seed.

Delete then cleared exactly the 16 × 32 right-hand pixels in the independently decoded full 512 × 512 export. Undo matched the original RGBA and Redo matched the exact cleared result. Bucket also matched its full-image oracle and exact Undo and Redo earlier in the workflow. The probe changes only ticket code. 6194 remains a diagnostic guest because the separate late-Cancel race is still being verified in V3.

The same corrected headed workflow on the stable normal React preview 6186 passed in `20261213T200723988Z-23928-jaxsuo`. It verified each public visible region transition, exact final Wand clipping, full-image Undo/Redo, and the independent Bucket pixel/history oracle.
