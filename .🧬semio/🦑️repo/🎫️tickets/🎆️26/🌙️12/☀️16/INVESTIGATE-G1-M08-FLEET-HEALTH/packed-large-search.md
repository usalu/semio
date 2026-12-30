# Bounded Packed Content Search

Read-only low-priority search of locally available Git objects, in hash order. Only blobs in the selected byte band are checked; other objects, other sizes and unavailable copies are not covered. The checkpoint is a progress marker, not a proof of absence. Matches are preserved by content hash outside the ticket.

Checked blobs: 63444; objects observed in this pass: 17950; complete: True; error: None; matches: {}.

Byte band: 131073–2097152.

At 03:22 UTC the second pass reached the end of the ordered listing: 63,444 blobs from 131,073 to 2,097,152 bytes were checked with no target match. A known 730,753-byte object was independently identified and then found by the same search path as a positive control; no unrelated bytes were retained. This multi-pass search may miss objects added before its cursor between passes, and it does not cover blobs over 2 MiB or other machines.

At 03:23 UTC, none of 26,224 current loose-object files had a change time after the first search began, no hexadecimal fanout directory had a later modification time, and the pack directory modification time also preceded the search. These metadata checks support a stable local object set during the scan but are not an atomic inventory and cannot exclude deleted or externally altered copies.
