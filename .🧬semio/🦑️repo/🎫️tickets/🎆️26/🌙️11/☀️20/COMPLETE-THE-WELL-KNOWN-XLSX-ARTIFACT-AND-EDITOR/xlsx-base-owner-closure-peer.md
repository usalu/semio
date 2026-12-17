# XLSX base owner source closure peer fold

All 21 staged paths were folded from the coordinator snapshot through seven post-snapshot segments. All 19 origin heads stayed unchanged during the scan; g1-server was at segment 1464, byte 16797, HLC `1797070241425-000000-g1-server`. No fold errors; local path states rechecked after the fold: unchanged.

Ten new paths are absent on the peer, four existing paths match, and seven existing paths differ. The exact peer records and digests are in `🗑️generated/xlsx-base-owners/closure-peer.json`. Fresh differing blobs not present in the earlier checkpoints were verified against Store digest and length and saved by digest in `🗑️generated/xlsx-base-owners/closure-peer/`.

Two staged moves remove source paths that differ from the peer:

- `✏️editor/array-command-job.rs`: local `a6d226bb1a3079847c1fbe9840e3ef381072975dde460eac452662590ea4eb04`, peer `a7632e24597cbc2d5a866d8facea8db3fc364b1eb92d6c7ba44c740ad18d4449`. Local adds range selection, progress, bounded repeated work, general fallback and forwarded-owner retirement. The peer-side replaced lines are older simpler forms of the same operations; no independent peer-only function or standalone branch appeared in the line comparison.
- `✏️editor/array-creation-work.rs`: local `f3c07730f68b3a3321a258f453e6f938ed77261f5fbf5adb2500182c68f2daf4`, peer `afa9e7d186ebe964d77810b2c0a7831eeb4d07114cd7da16f07e20f613a557da`. Local adds range cache preparation, authoring, append, multi-mutation publication, child/preview return and associated retirement. Peer replaced lines are the simpler single-numeric flow; no independent peer-only function or standalone branch appeared in the line comparison.

Those two observations are not proof of behavioral supersession: review the retained state machine, cleanup and dependency graph as a unit before accepting the moves. Array-anchor-work, workbook.rs and edit-rules match their peer preimages. The new array-work destination files, viewer and edit-rules leaf manifests and facades, and copy-packet file have no peer entries at this cut.

The other five differences are the previously documented workspace manifest, base manifest, base facade, editor root and clipboard source. The peer workspace retains snapshot-model while local adds multiple extracted source packages; the peer editor and clipboard use older shared-string and non-locale copy APIs. Reconcile package closure and presentation behavior explicitly. Coordinator state can advance after the captured heads. No live source or Store was modified.
