# asy14 - fleet sync of the roots outside the framework

Scripts: `asy14-apply2.py` (replica rules: file equals index blob -> remote content, pre-image in `🗑️generated/asy14-preimages/`; locally edited -> `git merge-file` against the index blob; conflicts untouched; remote-only files added), `asy14-apply3.py` (all roots except `🧰️framework/`, `✏️s/`, `🌎️hub/`), `asy14-dropgeneric.py`, `asy14-checks.sh`, `asy14-checks2.sh`. Per-file decisions: `🗑️generated/asy14-log.jsonl` (replaced / merged / added / conflict). Per-run json: `asy14-apply-{s,p,b,rest}.json`.

## Result (✏️s + 🌎️hub)
About 5300 replaced, 800 merged cleanly, 4800 added, 43 conflicts left untouched (listed below). The `rest` roots run (tickets, tests, other top-level files) is slow on the shared store and is listed in `asy14-run-rest.out` when done.

## Hand fixes after the sync (today's puzzle work kept)
- `#[retire_owned(cold_ceiling = 4096)]` removed in 11 puzzle schema files (3d x4, 2d x5, 5d x2); the remote derive only knows `recursive`.
- The framework trait `ArtifactPack::decode_pack_from_source(&dyn ByteReadSource, ..)` has a default; the 196+27 `decode_pack_from_source<S: ByteReadSource>` overrides under `✏️s/` and `🌎️hub/` (also a duplicated remote copy in stdio xlsx/binary) were removed by `asy14-dropgeneric.py` so the default applies. `unwrap_binary_source`, `decode_document_from_source`, `decode_pack_from_source_owned` no longer occur.
- `OwnedSerializerFactory { id: .., }` -> field `id` dropped in 2D `🚪️io/📤️export/📦️owned/🦀️.rs`.
- stdio `📦️codec/🫳️borrowed/🦀️.rs` stays local (conflict): its `JsonWriteNode::Octets` refusal arm compiles against the framework enum.
- Hub `🧩️puzzle/🧩️component/🛂️.descriptor.semio` (binary, generated) conflict: local kept; regenerate with the build.

## cargo check (exit 0)
stdio contract-editing-patch, procedural-3d-model, 2D unit tests (`--features testkit`), 3D model, 3D editor, 5D editor (`semio-s-artifact-puzzle-5d-puzzle5d`), dev flow workspace. Logs `🗑️generated/asy14-chk-*.log`.

## Locks
`cargo update --workspace --offline` for root, 2d, 3d, 5d, puzzle, puzzle bridge, stdio, procedural generation3d, hub. `repo dependencies lock --scope ✏️s` and `--scope 🌎️hub` done; `repo dependencies sync` started for both.

## Conflicts left untouched
- `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/RASTER-PLUGIN-END-TO-END/raster-octet-migration-remainder-2026-12-08.md`
- `✏️s/🔌️plugins/🏗️fem/🏭️bridge/Cargo.lock`
- `✏️s/🔌️plugins/💠️lowpoly/🏭️bridge/Cargo.lock`
- `✏️s/🔌️plugins/📸️remodel/🏭️bridge/Cargo.lock`
- `✏️s/🔌️plugins/🔋️energy/Cargo.lock`
- `✏️s/🔌️plugins/🔋️energy/🏭️bridge/Cargo.lock`
- `✏️s/🔌️plugins/🔋️energy/🧩️extensions/🌦️epw/Cargo.lock`
- `✏️s/🔌️plugins/🔱️trinity/🗿️artifacts/🔌️jack/Cargo.lock`
- `✏️s/🔌️plugins/🖍️draw/🏭️bridge/Cargo.lock`
- `✏️s/🔌️plugins/🖨️raster/🏭️bridge/Cargo.lock`
- `✏️s/🔌️plugins/🗄️stdio/📇️registry/🧬️contract/✏️editing/🩹️patch/📦️codec/🫳️borrowed/🦀️.rs`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/⚡️idf/Cargo.lock`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🌐️html/Cargo.lock`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🌦️epw/Cargo.lock`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🎥️mp4/Cargo.lock`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📑️tsv/Cargo.lock`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📼️avi/Cargo.lock`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🔊️wav/Cargo.lock`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/✉️base/🏭️bridge/Cargo.lock`
- `✏️s/🔌️plugins/🧩️puzzle/Cargo.lock`
- `✏️s/🔌️plugins/🧱️block/Cargo.lock`
- `✏️s/🔌️plugins/🪐️space/🗿️artifacts/🪐️space/Cargo.lock`
- `✏️s/🔌️plugins/🪐️space/🫀️catalog-documents/Cargo.lock`
- `🌎️hub/🧩️compositions/🧩️puzzle/🧩️component/🛂️.descriptor.semio`
