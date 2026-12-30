# Bounded Packed Content Search

Read-only low-priority search of locally available Git objects, in hash order. Only blobs in the selected byte band are checked; other objects, other sizes and unavailable copies are not covered. The checkpoint is a progress marker, not a proof of absence. Matches are preserved by content hash outside the ticket.

Checked blobs: 1; objects observed in this pass: 1; complete: False; error: None; matches: {'3098565fd62d761c9ed27a8e54645ffdd35973c64330bb2104ac141357d20d02': '000004010764c00275140e757d87e36d7eb3c753'}.

Byte band: 1–131072.

This was a positive control on a known existing Git object. Probe mode deliberately did not preserve the unrelated object bytes; the generic preservation sentence above applies to recovery searches, not this control.
