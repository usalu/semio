# Shard ingress linkage

The reply ledger imported `requireShardCommandIngressPageCountV1`, but the shard wire did not export it and the command codec ignored the supplied callback. Added the validator to the shard's existing page-limit authority and reused it when paging. Archive command encoding now applies it to the measured encoded extent before allocating or reading payload bytes.

The existing protobuf-oracle archive-ingress test first reproduced the missing-export error. Its CopyDocumentArchive cases incorrectly expected 2,048 pages; the independent Rust command ingress `command_maximum_bytes` assigns tags 32, 43, 52 and 53 the archive ceiling of 32,784 pages. The fixture now tests that current boundary. `repo test-file` passes the ingress test (20 assertions) and the app-channel package entry test.
