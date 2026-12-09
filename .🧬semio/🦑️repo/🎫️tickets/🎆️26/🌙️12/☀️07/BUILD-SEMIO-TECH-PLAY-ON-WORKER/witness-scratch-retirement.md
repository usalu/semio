# Witness Scratch Retirement

`processWitnessStringsV1` creates a process-private temporary directory and a paged string table `strings.bin`. The open descriptor remains in the table for its lifetime; offsets, lengths and hashes live in process memory, and the graph derives its witnesses from inputs. The exit handler closes and removes the scratch, but interrupted processes can leave it behind. This is not a persisted graph source.

The host census found a live graph-worker descriptor on `semio-witness-ct8KNe/strings.bin`, which was excluded. The retained `retire-witness-scratch.py` checks the same temporary volume, a six-character generated name, owner UID, 0700 directory, exact one-file roster, a same-volume single-link regular file, and modification and change times older than one hour. Its dry-run records device, inode and complete file identity; retirement rechecks the full `lsof` census and identity immediately before each descriptor-relative unlink. Nonmatching, changed or held entries are skipped.

Dry run `20261208T185327094Z-48932-ocr8cx` selected 456 directories totaling 12,070,154,240 allocated bytes. Authorized retirement `20261208T185339751Z-49168-fc1w8q` removed exactly those 456 and skipped none. Host free space increased from 5,431,361,536 to 17,238,618,112 bytes, a gain of 11,807,256,576 bytes (about 11.0 GiB). The live table was outside the candidate set.

This is a one-time host cleanup. A durable collector needs explicit process-lifetime custody and crash recovery; the existing exit handler alone cannot collect files left by an unclean exit.

## Second bounded pass

Dry run `20261208T203740255Z-72036-3z2bzw` selected 17 now-old process-private witness tables totaling 432,013,312 allocated bytes, with no open witness descriptors at census. Revalidation and retirement `20261208T203745157Z-72152-4ixuez` removed the 17 and skipped none. The host gained 423,280,640 bytes during the operation while the release remained active.
