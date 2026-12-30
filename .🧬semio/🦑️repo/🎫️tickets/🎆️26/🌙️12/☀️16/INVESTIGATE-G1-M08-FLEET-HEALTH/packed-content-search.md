# Bounded Packed Content Search

Read-only low-priority search of locally available Git objects, in hash order. Only blobs of 1–131,072 bytes are checked; other objects, other sizes and unavailable copies are not covered. The checkpoint is a progress marker, not a proof of absence. Matches are preserved by content hash outside the ticket.

Checked blobs: 1234241; objects observed in this pass: 427621; complete: True; error: None; matches: {}.

The last pass reached the end of its ordered listing at 03:16 UTC after 1,234,241 eligible blobs were checked, with no matches. The earlier 21:54 object inventory had three packs and 23,478 loose objects; the 03:16 inventory had four packs and 26,224 loose objects. The four pack file modification times precede the search start, but the exact time of loose-object changes is not established, so this multi-pass scan may have missed objects added before its cursor between passes. Blobs over 131,072 bytes and all other machines remain unsearched. No absence or loss conclusion follows.

At 03:23 UTC, none of 26,224 current loose-object files had a change time after the first search began, no hexadecimal fanout directory had a later modification time, and the pack directory modification time also preceded the search. These metadata checks support a stable local object set during the scan but are not an atomic inventory and cannot exclude deleted or externally altered copies.
