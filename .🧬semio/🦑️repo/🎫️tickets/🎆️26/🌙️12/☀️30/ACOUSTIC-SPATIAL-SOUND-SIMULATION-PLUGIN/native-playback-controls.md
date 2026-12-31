# Native playback selection

Playback selections are persisted per media window as bounded source and listener IDs. Empty IDs select the first item; an explicit missing ID is unavailable. Resolution computes bounded ordinals from the supplied room snapshot, keeping the selection tied to that revision. The editor admits typed selection mutations through its window-config lane. English and German controls are staged for transport integration.

The shared JSON fixture covers first-item fallback, explicit IDs, and missing IDs. The native Rust test reads that fixture and checks size and field validation. The repository test-file call was still pending when this note was written; blocker g1-m21-791 records the delay.
