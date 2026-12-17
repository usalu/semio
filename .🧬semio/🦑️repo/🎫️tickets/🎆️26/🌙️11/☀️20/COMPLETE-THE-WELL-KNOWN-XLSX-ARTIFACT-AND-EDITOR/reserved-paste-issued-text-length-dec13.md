# Reserved Paste Issued Text Length

The staged framework parser now counts decoded UTF-8 bytes while it validates a JSON string. It records that length in the issued span and preserves it when the span is retained, read from a header field, or stored in the compact clipboard cell depot. Decoded text length, named member ordinals, and numeric bits have distinct representations. The cell depot still uses one 16-byte record per child.

The ASCII batch and one-byte fallback both account for the added counter in their copy quotes. Native character and surrogate handling uses the existing bounded character decoder. A future materializer can allocate the verified UTF-8 size and decode directly into that allocation, avoiding a separate measurement pass. The current patch does not add that materializer or consume formula and error objects.

## Verification

- `20261212T230614266Z-9783-lp2jem` matched 454 JSON encodings against Python's JSON parser and UTF-8 encoder at three source page widths. The fixture covered empty text, long ASCII, literal UTF-8, escaped controls, combining characters, and surrogate pairs. The smallest modeled source pages used an eight-unit Work limit. The earlier stale-route, covered worksheet, and typed scalar checks also passed.
- `20261212T230650348Z-10372-39qba2` also verified text length at the packet header boundary, the compact cell depot, and the 16-byte record size. This fixture uses current parser logic with modeled source and allocator types. The numeric-source quote specializations passed syntax validation and remain unverified in a real native Cargo run.
- Exact staged source digests are in `🗑️generated/json-issued-text-length/inputs.json`. Live product sources and the existing native test cuts were left intact.

The real native tests remain queued. This round's dry-run found no proven reclaimable task-owned cache that could be safely removed without disturbing work, and the latest fleet audit found no ready worker. The isolated browser fault-settlement fixture passed 25 tests and 60 assertions after diagnostic expectations were updated, including notice, ledger, and cancellation checks. That fixture does not exercise the published XLSX browser workflow. [Disk dry-run](disk-reclaim-dry-run-dec13.md), [browser fault-settlement audit](operation-fault-settlement-audit.md).
