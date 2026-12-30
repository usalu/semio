# Renderer held-release path — December 28

The live Sourcing renderer link at 11:38 UTC reported one missing export across 2,450 reachable modules. Paint2d's editing overlay had adopted `registerHeldReleaseSourceV1`, while the shell input ledger still recognized only its existing viewport gesture lanes. The mounted Paint2d host also supplied no shell gesture identity to the overlay.

The input ledger now lets an owned surface register a callback for its outstanding held release and includes those callbacks in the shell's established `runAfterReleaseV1` path. Paint2d supplies the exact shell root ref used by keyboard history. A held stroke's existing promise settles on the addressed edit outcome or cancellation and cleanup removes the callback. Independent shell roots never wait on one another.

Before the change the focused ledger test reproduced the missing export. Afterward seven tests passed, including multiple pending releases, sibling shell isolation and registration disposal. The mounted paint suite verified that Undo waited from actual pointer down through the brush edit's outstanding dispatch. The targeted paint run passed three cases. On the latest link, all 2,450 Sourcing browser modules resolved with no missing imports. The seven-stage World host port check also passed with 237 returned fields and no unprovided dependency.

The separate native retry remains governed by the host. This renderer verification did not produce or claim an exact Pages browser receipt.
