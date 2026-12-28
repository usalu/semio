# Native automatic reload

The native file watcher previously handed a complete runtime catalog to shell boot. This remounted plugins that had been unloaded and closed the shell's current document and directory home before validating the replacement components.

The watcher now compares the latest catalog digests with local resident bridge entries. A new or previously unloaded owner is excluded. A changed resident goes through the same dependency, active-document, resident-actor and byte-integrity preflight as an explicit native reload. Unchanged entries and remote mounted programs are preserved. If the catalog removes a resident or provides no digest, the last resident generation remains in place. The normal admission path may load an additional prerequisite required by a replacement candidate.

Four portable cases cover unchanged peers, unloaded entries, local-only residents, missing digests and removed candidates. Ajv validated the fixture and the independent JavaScript oracle agreed with all cases. Both edited Rust modules passed syntax parsing. The isolated test of the extracted production selection function passed all four cases. The end-to-end native renderer run is pending. The watcher still observes installed component files, so a change only to the runtime manifest can be picked up through explicit reload.
