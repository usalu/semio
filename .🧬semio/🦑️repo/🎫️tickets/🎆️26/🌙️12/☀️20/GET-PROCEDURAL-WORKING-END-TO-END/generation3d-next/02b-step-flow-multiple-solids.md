# 02b · flow STEP import with several solids

`StepSolidDecode` certifies up to 64 solids in ascending instance order (`ready(index)`, `solid_count()`); flow builds each with `SolidGroupPublication` and publishes one compound atomically. Cancel rolls every member back.

Still refused: `MAPPED_ITEM`, assemblies, differing length units, more than 64 solids (and the table limit of 16384 instances). No result notice: the `00` contract did not exist.

Unverified (never compiled). Needs: step-geometry, brep native registry/engine, spatial-kernel session, flow brep lib + `original-exchange`, `original-step-import.test.ts`. Stack: 01, 02, 02b.
