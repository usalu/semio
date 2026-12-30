# Allocate attachment IDs with one suffix index

An attachment keeps its original ID when unused. Duplicate names reserve only canonical decimal suffixes of that exact name and select the first gap. The add path builds one ordered index of those numeric suffixes, so 10,000 similarly named attachments no longer trigger repeated scans of the embedded-file table. Existing names with different punctuation, zero padding, or extra trailing text retain their original meaning.

The source regression passed after failing before the change. SQLite independently passed six neutral cases, including exact Unicode names, gaps, noncanonical lookalikes, nested suffixes and 10,000 consecutive names. The pinned Rust compiler type-checked the extracted production allocator with those six cases and a minimal snapshot stub. The managed executable run was canceled after 185 seconds without memory admission, before rustc started. Full product/browser acceptance and attachment download custody remain pending.

- [Neutral name vectors](attachment-suffix-vectors.json)
- [SQLite name oracle](attachment-suffix-oracle.py)
- [Native test driver](attachment-suffix-native.mjs)
