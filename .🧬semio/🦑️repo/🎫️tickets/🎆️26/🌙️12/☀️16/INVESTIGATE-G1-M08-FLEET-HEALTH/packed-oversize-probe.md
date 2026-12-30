# Bounded Packed Content Search

Read-only low-priority search of locally available Git objects, in hash order. Only blobs in the selected byte band are checked; other objects, other sizes and unavailable copies are not covered. The checkpoint is a progress marker, not a proof of absence. Matches are preserved by content hash outside the ticket.

Checked blobs: 6; objects observed in this pass: 25702; complete: False; error: None; matches: {'96bd2eeb4244a22c94fbfa0505f73321374d5a5f7cfd5c0cae74280de16ab7ba': '0238641d46a177b8734139b44ef0edd5232362ba'}.

Byte band: 16777217–1073741824.
