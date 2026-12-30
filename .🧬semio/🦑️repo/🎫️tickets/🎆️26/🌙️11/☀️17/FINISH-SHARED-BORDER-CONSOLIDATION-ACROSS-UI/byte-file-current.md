# Byte-file source eviction

The shared mesh renderer imported `onEvicted` from the byte-file source, but the live source did not provide it. Restored a bounded least-recently-used object URL cache with eviction notifications and explicit leases, so a live source cannot be evicted. Per-reader aborts release only their own lease; the final pending reader cancels shared work. The initial caller can start reading an oversize load before its temporary lease retires.

The existing fixture-driven tests were present but their eviction and cancellation JSON vectors were absent; both are now supplied. The Bun source suite passes all 12 tests, including a new oversize handoff regression. Tests use the independent `@noble/hashes` reference for byte-file addresses and the in-repository IndexedDB double. The renderer mounted-close suite is owned by the coordinator.

## Files

- [Byte file source](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🫙️byte-file-source/🟦️.ts)
- [Source regression suite](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🫙️byte-file-source/🧪️tests/🟦️.ts)
- [Eviction vectors](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🫙️byte-file-source/🧪️tests/eviction.json)
- [Cancellation vectors](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🫙️byte-file-source/🧪️tests/cancellation.json)
