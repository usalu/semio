# Native Paste Worksheet Work

The staged worksheet worker now coordinates the original native packet's worksheet selection, cursor birth, discovery, retained revisions, sealed authority and worksheet indexing. It exposes the existing array-ready and indexed states to separate downstream routes. On close, it drains the index before discovery and releases selection metadata only after the parent retains the packet for its own retirement.

The original ingress transition previously consumed its completed handoff on entry to geometry. Selection, cursor birth and indexing require that same handoff to authenticate the packet and request slots. The staged transition now consumes only interim receipts and retains native and text terminal handoffs through their receiving phases. Its copy demand distinguishes the phase change from clearing an interim receipt.

Run `20261213T032452096Z-25811-8ky1ao` passed two focused Rust tests on the exact staged worksheet worker and ingress handoff. The fixture models child internals and Store scheduling. It checks scalar and array-ready routing, rejects a substituted packet slot, verifies that follow-up steps still use the original handoff and checks that worksheet retirement leaves the packet with its parent. All three complete candidate sources also parsed. Digests are in `🗑️generated/paste-worksheet-work/manifest.json`.

Registered paste still uses the synchronous editor path. The production worker must own the complete native ingress exchange in stable slots, drive this worksheet worker, finish scalar and array mutation, and return the normal publication, history and cancellation outcomes. Its outer scheduler must quote the assembled children's retirement before enabling registration. The staged insertion session remains separate and has structural evidence only. [Insertion session](insertion-reserved-session-dec13.md)

The local host reported 3.50 GiB free with managed cleanup active. Fleet status showed zero ready or idle workers, and the local worker remained at stage 2/5 in backoff. The existing macOS BCF receipt establishes only the earlier source cut. [Mounted evidence](reserved-worksheet-pinned-future-dec13.md)
