# Preserved image loss

At the bounded sample both `unmounted-rust-device-dec17.img.gz` and `recovered-rust-dec17.img` were absent; their capture and stage proof JSON files remain but contain no image bytes. The local mesh collector log directly reports removal of the archive at 09:16:59.551 UTC and the sparse stage at 09:17:01.414 UTC. Its reported allocated-byte figures do not independently establish reclaimed physical extents.

Earlier custody reports establish no independent complete image backup or APFS snapshot; the retained placeholder is an empty directory image, not a copy. The prior collector log had reported no local snapshots in an earlier pass, which does not establish a complete current system backup inventory. The original unmounted kernel-associated device was the previously verified full-byte source; this file-only review did not establish its current availability or identity. No undelete, image attachment, device operation or cleanup was performed.
