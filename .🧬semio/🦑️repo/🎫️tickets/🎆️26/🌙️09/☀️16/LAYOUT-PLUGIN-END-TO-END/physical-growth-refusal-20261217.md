# Physical growth refusal

The lane growth refusal now chooses localized physical-filesystem wording when the existing host-bound reservation decision says physical available space limits the synthetic envelope. It reports the filesystem path, available bytes, growth, margin, floor, peer reservations and shortfall, with physical-space or placement remedies. The existing envelope-bound message is unchanged.

A neutral JSON fixture with schema covers both decision branches. The focused pinned Bun test passed 26 assertions, comparing branch choice with SQLite and checking both languages preserve the required quantities; it ran from /tmp without a build. Run 13 uses its previously captured source and does not demonstrate adoption of this change.
