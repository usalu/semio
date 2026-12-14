# Issued BCF Version Entry

The `🗑️generated/zbc-bcf-version` two-file stage adds the mandatory first BCF 2.1 member as a static-byte cursor bound to one finished IFC graph identity, issued snapshot lease and revision, operation and original parent. Fixed cursor admission and retirement are paid, and each prepared byte remains pending until commit; cancellation refuses publication but permits close. Graph identities are monotonic checked process-local values, so moving a graph does not invalidate its identity and replacing another graph at the same address does not reuse it.

The staged Rust test compares the output to the ordinary XML codec and covers denied grants, repeated pending bytes, foreign lease, a second graph on the same lease, cancellation and close. It has not been compiled or run. Independently, Python zipfile and ElementTree verified the historical BCF version entry, and compared its exact 117 bytes to the staged literal in run 20261212T085804744Z-97868-07j8vi. Historical bytes are not current mounted acceptance.

The cursor supplies only bcf.version, no heap-backed XML, ZIP or output queue. Markup, viewpoint, selection resolution, source-funded graph production and multi-entry archive publication remain open; the command is not mounted. The caller must retain and authenticate the IFC graph and source for each turn.
