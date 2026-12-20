# Preserved Bytes

At inspection, `.cache/f/lost` contained 441 directories. Of these, 437 had `.lost.json` records and each corresponding preserved file matched its recorded byte count and SHA-256 digest. The remaining four contain nested trees rather than `.lost.json` records; that check does not verify their contents or establish whether any preserved version has already been incorporated in the shared tree. No preserved files were restored, acknowledged or deleted.
