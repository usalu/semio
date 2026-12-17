# Compiler image commitment accounting

The managed compiler image-shard path passed every positive `image.json` size to the host image commitment calculation. Directory partitions share that receipt filename. With a missing `fixed.dmg`, an unrelated directory partition received an image growth charge even though its actual usage belonged to the directory ledger. The filesystem fixture reproduced the extra row in `20261217T075224092Z-26406-lmp4ro`.

The measurement now excludes a directory receipt only when the published identity and envelope match its original directory anchor, the real directory attachment is recognized, and no image entry is observed. A real image stays counted even when an anchor is present. Incomplete image records, invalid anchors and mismatched geometry or identities retain the conservative commitment. The existing shard-ledger scan and Darwin layout cap continue to apply.

All 11 commitment tests passed in `20261217T075451031Z-28448-j207j1` under a 256 MB grant. Independent Python arithmetic and SQLite classification agreed. The real filesystem cases covered a directory, a conflicting image, an incomplete image commitment and invalid, foreign and stale anchor associations.

On this checkout, five published directory partitions were contributing 15,099,494,400 bytes (14.06 GiB) of false image commitments. Between samples `20261217T075343484Z-27571-46cfvy` and `20261217T075451031Z-28448-j207j1`, the reported commitment fell from 55,474,421,760 to 40,374,927,360 bytes, with measured allocated blocks and the commitment ceiling identical. This was a read-only measurement of the actual cache root. It did not free physical space, start a shard, qualify a compiler volume or activate a release.

The 96 GiB compiler request still exceeds the 32 GiB single-image cap. Existing signed-build measurements do not establish an appropriate replacement compiler capacity. [Compiler capacity evidence](release-compiler-capacity-evidence.md)
