# Stale Generated Log Compression

`stale-log-compress.py` only examines direct children of this ticket's `🗑️generated` directory. It selects regular single-link `.log`, `.txt`, and `.jsonl` files at least 48 hours old, at most 256 MiB, with no existing `.gz` sibling; names containing `hub` or `sourcing` are excluded by default. Repeat `--closed-log BASENAME` to limit the run to exact historical basenames after verifying their owners stopped. All file age, closure, scratch and allocated-block checks still apply. The canonical live Hub log is always excluded. Candidates are largest by allocated space first, with oldest first among equal sizes. When the filesystem exposes its allocation size, files occupying at most one allocation unit are skipped. The archive must reduce allocated bytes where the filesystem exposes allocated block counts. A successful native `lsof` closed-file check is required before and after compression. It never prints paths or contents.

Dry run is the default. It does nothing when free space is at least 14.5 GiB or the directory is absent; otherwise it reports only a preliminary count. Actual compression requires `--apply`, free space below 14.5 GiB, `lsof`, an unchanged closed file and temporary space for one candidate and one streaming chunk. A single worker compresses one candidate at a time using gzip level 1. Work stops at the 30-second budget, candidate exhaustion, or 15 GiB free. Each individual lsof call has a three-second timeout, so the elapsed limit is approximate. The 13.5 GiB hard build watermark can trigger recovery. The scratch check bounds each staged archive independently. Disk usage is rechecked before each candidate, and the space can also be used by other processes.

Compression streams to a same-directory temporary file, verifies decompressed byte count and SHA-256, preserves permission bits and modification time, and publishes without overwriting an archive. The original is removed only after repeated identity and open-file checks. Compression that expands a file is skipped. Data is losslessly recoverable, but ACLs, extended attributes, ownership, access time, and other metadata are not guaranteed. `lsof` is a point-in-time check: an uncooperative process can open a file after the final check. Run only when old owners are known to have stopped. The tool does not claim a lock on writers.

Expected reclaim ranges from zero to less than the eligible original bytes, depending on compressibility and the work limits; no fixed reclaim is promised. In particular, files larger than 256 MiB are skipped. Restore a chosen archive with system `gzip -d -- <archive>.gz` after ensuring the original name is absent; `gzip -dc -- <archive>.gz` can verify or recover bytes without removing the archive.

From the repository root, inspect with:

```sh
repo tools exec --light python -- .🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️01/SOURCING-END-TO-END/stale-log-compress.py
```

When the pressure and stopped-owner conditions hold, opt in with the same command followed by `--apply`. Test with:

```sh
repo tools exec --light python -- .🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️01/SOURCING-END-TO-END/stale-log-compress-test.py
```

The isolated test uses disposable fixture data under generated, verifies the output with the system gzip implementation, and simulates both insufficient scratch space and a hard build watermark with sufficient scratch space. The hard-watermark fixture failed before the scratch check was corrected.
