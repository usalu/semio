# Native mailbox FIFO custody

The command-only ArtifactMailboxReceiver::try_recv previously called the general dequeue and silently dropped Catalog or Atomic items it did not recognize. A private blob source and its admitted atomic frame could therefore be destroyed merely by polling the wrong convenience API.

The command-only receiver now checks the FIFO head under the mailbox lock and leaves every non-command owner in place. Its async recv waits rather than reporting closure when a catalog or atomic owner is at the head. When the general receiver takes that owner and exposes a command, it wakes the waiting command receiver. Command order and the existing queue bounds remain unchanged. A missing specialized consumer can still stall the FIFO; this is explicit retention rather than a durability receipt or permission to discard.

The language-neutral fixture and authored native Rust tests cover a real private source carried in a Catalog item, preservation of its content, pending command receive and subsequent wake, and a test-gated Atomic frame with the same original allocation and private source. The tests compare the source address with the independent BLAKE3 library. Ajv plus an independently expressed FIFO/Buffer oracle passed in run 20270101T133117578Z-4922-ia9w6n. The Rust tests and actual actor mailbox were not run.

This closes a concrete source-loss path but does not enable atomic actor intake, prove producer drainage, issue a NativeBlobBinding, or establish grouped History, folder durability or GC exclusion.
