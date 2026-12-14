# PDF Metadata and Products Recheck

Read-only recheck on 2026-12-13 after the 18:39/18:15 evidence. The three current owner schemas still contain zero literal `stdio-pdf-1-7` occurrences, with unchanged SHA-256 values:

- Root request `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🌱️birth/🧬️schema/🔣️.json`: `7de0b324ba4145602218f516558a40db9225ad9c60623b196754f14b67c1bef0`.
- Prepared renderer `🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🏗️builder/🌐️vite/📥️artifacts/🕸️engines/📸️prepared/🧬️schema/🔣️.json`: `3c95ce8f4e4919b1a9157b01d2b93950604fe646d45cc3505cec14382c4c0991`.
- Descriptor emitter `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖨️describe/🛠️emitter/🧬️schema/🔣️.json`: `96e3ab08824d525274775887f9612f4dfe2566b9770bec240528a389014e01ce`.

The actual Products journal `.cache/b/p/m/storage-events.jsonl` is unchanged since 2026-12-02 19:56:42 UTC, SHA-256 `95e81195055435753822b64a38afec49f5f6b94ddd49f31d21bcb2e12b9a3cb1`: two reserved-and-committed allocations, 32,209,108,992 publication bytes and 1,075,838,976 persistent-state bytes. The parent image record `.cache/b/p/image.json` SHA-256 `e8a5766193864c280b398a47ba61db904e721b28796581d9d5c5bb9d01617b81` records maximum physical bytes 33,285,996,544 and filesystem bytes 33,284,947,968. Arithmetic leaves 1,048,576 unassigned bytes; increasing publication to the recorded filesystem amount needs 1,075,838,976, exceeding that by 1,074,790,400. This agrees with the prior accounting; it does not demonstrate that a new request was made or capture its current requested amount, actual filesystem free space, or future owner admission. Product and persistent receipt files still match the journal allocation amounts. The nested persistent journal is a child allocation, not an additional parent debit.

No launcher, allocation, journal, preview or shared source was modified; no managed launch was attempted. This bounded file read is an instantaneous observation and does not hold a storage lease.
