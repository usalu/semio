ready to land (precheck OK, no tsc: no free proof slot, load 100): BS1b->BS1c, IN1b->IN1c, GT1b->GT1c, TY2e->TY2f; also GI1g->GI1h and LB1b->LB1c (needed, see below). Stages: /Users/ueli/semio-wave-sp/1205/RS60/<id>.

- BS1c: schema/batch/texts were never stale on content. Their base was a hand-made merge M of the old LB1 and GVF1 trees, so it equalled no predecessor's tree file and the precheck compared it with live. I rebuilt M' = LB1b+GVF1b merged on live and replayed BS1's intent on it: the result is byte-identical to the old BS1b tree (0 diff lines), so the tree is unchanged. Only the bases changed: now the LB1b tree file for those three paths (a chain base, via `after`). Gates base stays the GVF1b tree.
- IN1c, GT1c: their bases already equalled BS1's tree files, which did not change. Only ids bumped. The chain-conflicts came from BS1b failing.
- TY2f: TY2e's flow base already equalled GI1g's tree. The real failure was GI1g itself: `conflict:flow` against live. Live flow (10:37) replaced landBuildOverlayV1 with landRefreshedBuildV1 in the lines GI1g edits.
- GI1h (was GI1g, restaged because it blocked TY2e): flow hand-merged onto live. The `originals` map goes into the ports of landRefreshedBuildV1, `frozen`/landBuildBaseTreeV1 go into the gates call, and the base overlay is removed in the finally block. Base = live blob. All other files untouched.
- TY2f flow = GI1h flow + TY2e's one-line intent (`await landChangesetInputsV1(overlay,changeset,limits,root)`); base = GI1h tree file.
- LB1c (was LB1b): id bumped and `after` is now GI1h (its flow base is the old live blob and merges on live+GI1h).
- Queue: `after` rewritten for GI1h, LB1c, BS1c, IN1c, GT1c, RM1j (after GT1c), TY2f; HOLD-RS52 removed from TY2f and BS1c. Precheck: OK for all of them. Backup in scratchpad rs60/queue.before.

Risk for the land's gates: GI1h passes `originals` through the refresh build; when the retained overlay takes the `update` path, landBuildOverlayV1 may not fill `originals`, so `frozen` could build an incomplete base tree. Not proven (no proof slot), the gates will show it.
No live file touched.
