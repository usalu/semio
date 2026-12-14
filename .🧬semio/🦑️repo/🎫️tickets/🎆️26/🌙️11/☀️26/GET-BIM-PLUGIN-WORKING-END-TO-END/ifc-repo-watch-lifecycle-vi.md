# macOS Watch Root Lifecycle: VI

VI stages only the native watcher source and its integrity pin. A closed macOS root observes its stop flag and synchronously retires its stream on the serial dispatch queue. The generation invalidates stale callbacks and queued replay jobs, while the dispatch queue finalizer owns the state and Core Foundation arrays until its queued work drains. Root and exclusion CF strings are released after their arrays retain them. Startup failure releases the queue; replay reopen failure wakes the root for cleanup and reports the error from the Rust worker rather than unwinding across an extern callback. Linux and Windows backends are unchanged.

The macOS-only hub fixture opens, closes and reopens the same root, asserting equal successful stream starts and releases and one queue finalization per root. It has not been executed: no compiler capacity was reserved for this task. The source pin was checked against the staged bytes. No live source was modified.

Existing rejected-exclusion behavior remains unchanged; its pressure and reconciliation policy need independent treatment. The observed lifecycle leak has not been established as the cause of the original pause.

Apple documents that [stream invalidation unschedules the stream](https://developer.apple.com/documentation/coreservices/1446990-fseventstreaminvalidate?changes=_7&language=objc) and that [pending queue work retains its dispatch queue](https://developer.apple.com/documentation/dispatch/dispatch_queue_create).
