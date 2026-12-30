# Disk reserve recheck

No new objectively replaceable item exceeding 1 GiB was established. Immediate ticket-generated children are each below 1 GiB allocated; `🗑️generated/28` is 719,252 KiB and holds current reports and evidence, so it is not a deletion candidate. Prior `release-1226` includes unique captures and must remain; see `📓️28-disk-recheck.md` and `📓️28-disk-recovery-0427.md`.

Read-only timed `du -sk` checks of `~/.rb/blobs`, `rm`, `rc-par`, `pg`, and `o` each timed out after eight seconds. `~/.rb/work` measured 774,136 KiB but ownership and holders remain unverified. These numbers do not establish exclusive physical APFS blocks: cloned blocks can be shared, and deleting an allocated file does not establish its reclaim. No new clone replacement or repo-declared retired cache was verified. No files were removed.
