# Draw snapshot admission trace

Read-only source trace; no native build or runtime reachability test was performed. Paths below are relative to the repository root.

## Owned VCS genesis

`✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🔨️modules/🏠️host/🧰️owned/🏟️arena/🔓️owned-field-decode/🦀️.rs` implements `begin_vcs` using `ArtifactEnvelopeFreshVcsAuthority::try_new(self.begin_snapshot(...), ...)`. `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/📦️codec/🧬️owned-schema/🌱️fresh-snapshot-target-and-vcs-authority/🦀️.rs` routes genesis tokens through that snapshot authority, waits for `FieldComplete`, publishes its reserved snapshot target, and admits it to the genesis pack. A paid semantic check before snapshot `FieldComplete` therefore covers this VCS genesis consumer. This does not claim coverage of event replay or independent typed record/SQLite paths.

## Embedded member open

`✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🔨️modules/🏠️host/🧰️owned/🦀️.rs:86` registers Draw in the Layout space-member macro with `DrawingMemberStoreProducer`. The producer at `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/💾️store-preparation/🏭️member/🦀️.rs:25` selects `OriginalRecordMemberSnapshotOpen<DrawingSnapshot>`. Macro dispatch in `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🎲️space-members-macro/🦀️.rs:135` starts `InitialMemberStoreOpen`, which calls that associated open at `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧩️composition/🚪️open/🏭️operation/🦀️.rs:317`, then accepts its ready snapshot at line 534. The independent receiver lives in `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧩️composition/🚪️open/🏭️operation/🫴️record/🦀️.rs`; it receives a typed snapshot from `NativeReceivingOriginal`, retires its parser/receiver, and publishes at `take_ready` line 239. It does not invoke Draw's owned field decoder. A paid semantic verification hook must run on the typed snapshot before this publication, with the same bounded traversal and retained retirement discipline. A producer-owned snapshot verifier operation would avoid hard-coding Draw semantics in the generic receiver.

This establishes a real embedded Layout member route in registered source, not a proof that a particular browser or desktop release invokes it. Verify the actual release input roster and execute a mounted-member fixture before asserting native Wasm closure or runtime coverage.

## Standalone and SQLite boundaries

Draw's artifact descriptor at `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🦀️.rs:140` registers `bare_artifact_codec_with_owners` for `DrawingSnapshot`. Its factory `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/📦️codec/🏭️factory/📥️lifted/🏪️store/🦀️.rs:96` separately exposes typed DSL compilation (`parse_document_text`) and pack-to-mirror parsing (`parse_document_pack`, line 116). Those are non-owned-decoder entry points in a registered codec; source inspection alone does not establish that ordinary mounted guest/desktop initial store open takes either path.

`✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/🦀️.rs` has two distinct reconstructions: native snapshot decode calls `decode_sqlite_snapshot_record_native` and `__dsl_from_record_controlled` (lines 139–152), while `ArtifactSqliteSnapshot::from_sqlite_database` calls `reconstruct` (lines 123–132, 168–171). The subset validator at line 166 checks owner dialect and SQLite schema, not pattern opacity semantics. Existing first-release and SQLite tests exercise reconstruction, but production browser/desktop reachability and release closure remain unverified. Do not equate SQLite reconstruction with the owned VCS path.

Recommended coverage: malformed pattern opacity fixtures for owned VCS genesis, registered embedded member open, native SQLite record reconstruction and typed DSL/pack callbacks, each proving refusal before snapshot publication and correct bounded cancellation/retirement. Keep event replay independently tested.
