# Bounded Packed Content Search

Read-only low-priority search of locally available Git objects, in hash order. Only blobs in the selected byte band are checked; other objects, other sizes and unavailable copies are not covered. The checkpoint is a progress marker, not a proof of absence. Matches are preserved by content hash outside the ticket.

Checked blobs: 1; objects observed in this pass: 84; complete: False; error: None; matches: {'bec4dcb911c5b47191c328dbd94f22df7df46fe40ef4258972832e543add9b8c': '0001f241a6bb3084f0755993cd980a237b48cec1'}.

Byte band: 131073–2097152.

This was a positive control on a known existing Git object. Probe mode deliberately did not preserve the unrelated object bytes; the generic preservation sentence above applies to recovery searches, not this control.
