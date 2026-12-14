# Retained paged hydration constructor audit

The live docs archive maintenance ladder moves the original decoded initial state and verified Pack pages to `RetainedPersistedDocumentHydration::from_decoded_pack(initial, pack, parent.digest(), ...)` after checking document/schema identity and obtaining the app owner catalog. Its existing constructor accepts `impl Into<ArtifactGenesisPack>`, retains both inputs and the supplied digest, and starts at `Phase::Begin`. The `From<ArtifactGenesisPackPages>` implementation selects the `Paged` variant without flattening. This is the existing ownership-preserving path for the paged caller.

`from_pack` takes a contiguous `Vec<u8>` and starts at `Phase::ScanPack`; it does not represent that paged handoff. `from_admitted_genesis` accepts an already admitted genesis, and is a distinct path. The current live caller already names `from_decoded_pack`. This audit was read-only and no build was run.

Sources: `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/📄️docs/🦠️envelope/📥️staging/🪜️maintenance-ladder/🦀️.rs`, `🏪️store/🧾️document/📜️history/💧️hydration/🧬️hydration-types-constructors-and-drive/🦀️.rs`, and `🌿️vcs/🚪️io/💾️binary/🌱️genesis/🦀️.rs` (latter two relative to the same modules root).

## Hydration work accounting

The sole live `note_hydration_work` call follows a Pending hydration step only after retained progress, original work units, or phase changed; the preceding assignment updates `active.fold` from the hydration report. The live `hydration_sequence` field is initialized but has no reads or writes elsewhere in the plugin tree. `last_native_work` records the history close path, not hydration. Current observed accounting is the real `cx` work and retained progress with `active.fold` for reported progress; an unchanged step returns empty. No evidence supports charging synthetic work or attributing hydration work to history close. Source: `🔌️plugin/🗃️document/🗄️document-archive-load/🦀️.rs` and the maintenance ladder above.
