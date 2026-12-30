# Archive capture frontier states

The live bounded document archive reader now carries its existing exact four-field `ArchiveCapture` through explicit Members, Store and Stale states. A successful member preflight moves to Store. A mismatch irreversibly marks the authority Stale; returning to the former frontier cannot revive it. Final acceptance consumes the authority and requires the Store state and the same frontier. The real caller still returns the existing document-changed fault and retains the current whole-frame limit.

The neutral schema cases exercise ordinary and repeated preflight, acceptance without preflight, change before and during Store capture, and change followed by apparent restoration. The independent AJV/SQLite test passed all six cases (one test, seven assertions). The Rust files parsed with tree-sitter; the Rust law and native integration remain uncompiled and unrun in this lane.

This fixed-size authority has no output payload or original edit lease and is still used by a single-call future. It does not by itself establish the retained quota, mounted operation, cancellation/retirement, serializer, page acknowledgement or recipient needed for large paged saves. The incoming `ActiveDocumentArchiveLoad` owns a different replacement lifecycle and is not reused as an outbound save owner.
