# Bounded Packed Content Search

Read-only low-priority search of locally available Git objects, in hash order. Only blobs in the selected byte band are checked; other objects, other sizes and unavailable copies are not covered. The checkpoint is a progress marker, not a proof of absence. Matches are preserved by content hash outside the ticket.

Checked blobs: 428; objects observed in this pass: 2969660; complete: True; error: None; matches: {}.

Byte band: 16777217–1073741824.
