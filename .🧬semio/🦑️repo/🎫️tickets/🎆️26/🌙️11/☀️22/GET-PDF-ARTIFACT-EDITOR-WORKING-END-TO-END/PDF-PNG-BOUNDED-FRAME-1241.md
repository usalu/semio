# Bounded compact PNG frame and terminal ownership

## Detached compressed frame

The compact cursor previously did a whole hash-chain search and block in one call. The test-local matcher now retains candidate, comparison offset and best match across fixed-size advances. Its individual search steps read at most one byte pair. The owning frame also advances Adler accumulation, seam insertion, token emission and history commit in separate bounded steps. It keeps both the source block and unfinished stream private and will not expose an intermediate encoded file. Failed admission leaves the input in the caller's slot. Cancelling during a match or after part of the window commit drops all private test-owned buffers and leaves no output.

- At seven-unit search slices, twelve streams matched the original retained encoder byte-for-byte and decoded with both the actual product inflater and independent Python zlib in `20261228T123647642Z-9845-bkgkv9`.
- The same twelve streams passed when every owning frame advance was limited to one unit in `20261228T124023707Z-28362-ax7ana`. This includes the near-`u32::MAX` case, allocation refusal before moving input, match/commit cancellation, and controls that verify no allocator request during the tested resume steps.
- The algorithm is detached. Its unit count is a bounded structural measure, not the framework's paid work/copy receipt. The model retires buffers by normal Rust ownership; actual Source admission, explicit release receipts, chunk checksum and PNG output transfer remain required for a product mount.

## Mounted terminal handoff

The existing mounted encoder separately allowed repeat terminal reads and moves after its output Vec had been taken. It now rejects terminal access once output ownership moved. This reuses the nonempty PNG invariant without changing the existing progress checkpoint. The actual extracted result, transfer and consuming methods failed the old post-handoff read in `20261228T124023707Z-28361-k465sy` and passed all terminal controls in `20261228T124033260Z-29244-36mwpa`. The real native suite now drives the current encoder, decodes its first full PNG and refuses all subsequent access. That suite still awaits managed compilation.
