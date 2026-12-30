# Bounded Packed Content Search

Read-only low-priority search of locally available Git objects, in hash order. Only blobs in the selected byte band are checked; other objects, other sizes and unavailable copies are not covered. The checkpoint is a progress marker, not a proof of absence. Matches are preserved by content hash outside the ticket.

Checked blobs: 1; objects observed in this pass: 61; complete: False; error: None; matches: {'650df053c7c63fa4cba3a3b8819cbce68f5b48759a35c1fbda9943137dee3ec1': '000131420b981c891009b70aaaf4399681bdf25f'}.

Byte band: 2097153–16777216.

Positive control on a known 2,772,116-byte Git blob; the expected object ID matched. Probe mode deliberately did not preserve unrelated object bytes.
