# Native folder byte references

The native actor now retains image and byte-file references from authored operations, received operations and archive reference lines. Folder writes secure both typed trees from the document or guest staging blob folders before recording the archive. Failed validation, missing pages or failed durable writes retain pending references and leave the archive unsaved for retry. The native relay temporarily queues byte-reference batches until shared upload gates are verified.

The focused verifier 🐍️verify-native-byte-folder.py compiled the actual folder-security helper with the repository BlobFolder and byte-tree implementations. It passed missing-root and missing-leaf refusal, retry and byte-identical reconstruction from a reopened folder. Actor-level archive and received-operation regression tests were added; full crate runs remain queued on host capacity and were not claimed.

Bootstrap currently writes a received opaque snapshot directly, without a snapshot reference receipt to secure its trees. This separate incoming bootstrap path remains unresolved and was reported to the coordinator.
