# Store release diagnostics

The repository source-limits report identifies two unconditional stderr writes in `store/🚪️io/📝️text/📇️head/🦀️.rs`, on corrupt or malformed cached-head fallback, and a native-target first-failure stderr write in `store/🧩️composition/🚪️open/🏭️operation/🦀️.rs`. The Store head format and member-open operations are used by the archive and document-load graph. These writes do not affect the retained failure values or fallback decisions.

`store/🧵️operation-wire/📦️output/🦀️.rs` explicitly gates its payload-bound diagnostic on `runtime_diagnostics_enabled()` and limits emission to eight reports. Its host-facing diagnostic intent is visible, but an equivalent typed destination has not been established. The claim index reported no owner while stale; changes to these shared files require coordination with active Store work.

The unconditional duplicate writes in the head fallback and member-open failure have been removed: corrupt/malformed cache still yields `None`, and the same original member-open failure remains owned and propagated. The explicit runtime-gated operation-wire output remains pending an equivalent typed diagnostic destination.
