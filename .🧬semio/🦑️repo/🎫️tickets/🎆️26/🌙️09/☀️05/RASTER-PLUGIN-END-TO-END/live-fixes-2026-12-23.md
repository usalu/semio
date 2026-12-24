# 🩹️ Fixes made in /private/tmp/live-1 only, to be compared with live before the playground starts

| File | Line | What | Claim in live |
|---|---|---|---|
| `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🎞️media/🦀️.rs` | 367 (`receive_media_export_original`) | `notices:Vec::new()` added to the `ArtifactDownloadOutput` initializer, as in `new` (E0063) | agent `3d963b23-9237-469f-99ce-7d9e8e7b91cc`, "download notices" |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🏛️ownership/⚠️failure/🦀️.rs` | after `plain_refusal` | method `PluginLifecycleFailure::contained_fault` added, mirroring `semio_framework_job::contained_fault`; callers `🧾️typed-operations/…/🔁️stall-witness-and-unit-advance/🦀️.rs:75,151` (E0599) | nobody (file last written 16:36, callers 17:38) |

`⏯️tool-run/…/🎟️job-admission-and-finalize-turn` (E0624, private `settle_faulted_tool_run`) was already corrected in live at 23:09; the clone took the live file.
| `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🏭️format-bridges/📦️packages/🦀️rust/Cargo.toml` | 60 | dev-dependency `lopdf 0.44` removed: the crate is not downloaded, so the raster Cargo.lock cannot be refreshed and nothing builds. Live has the same problem and needs the crate fetched (or the line out) before a playground can start | nobody claims it (changed 23:18, export change) |
| `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/Cargo.lock` | whole | refreshed offline (nothing downloaded): adds `semio-s-artifact-stdio-semio-drawing-pdf-import` and the registry crates of the `image` features (tiff, gif, jpeg …). Live needs the same before a playground can start | nobody claims it |

00:xx coordinator: missing modules (among them `✏️s/🔌️plugins/🗄️stdio/📇️registry/🧬️contract/🚚️carrier/🦀️.rs`, which existed only on g1-m10) were fetched with `fetch-missing-modules.py g1-m10 g1-m15 g1-m02` into live, only where nothing existed, and copied into live-1. Live is now more complete than any other machine. A further "couldn't find file": run the script again with those three origins.

| File | Line | What | Claim in live |
|---|---|---|---|
| `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🦀️.rs` | after `pub use semio_os_kernel::io;` | re-exports `Notice`, `Noticed` (diagnostic) and `IoFidelity` (io schema) added; `semio-base:330` imports them (E0432). No machine has them | nobody |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📸️jpg/🏅️standards/🔖️jfif-1.01/🪆️subsets/🧾️document/🚪️io/🦀️.rs` | whole | replaced by the copy of g1-m01 (22 Dec, mounts `📈️progressive`); live holds the 20 Dec version, E0425/E0433 in jpg-inferences | replica lag, compare before start |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📸️jpg/…/🚪️io/` | 5 files (`🦀️.rs`, `✍️encoder`, `🧮️transforms-and-tables`, `🔡️huffman-and-bit-io`, unit test) | taken from g1-m01 (all newer there); live holds older ones, E0624/E0425 with `📈️progressive` | replica lag, compare before start |

00:28–00:49 round 1: every stdio .rs/Cargo.toml newer on g1-m07 (9 files, `take-newer-from-peer.py`) and the modules missing in the clone (`fetch-missing-modules.py g1-m07`, run inside live-1, live untouched) taken into live-1.

01:0x rollback in live-1 only (coordinator: after 01:00): whole `✏️s/🔌️plugins/🗄️stdio` and the 15 raster files of the export change taken from r2; raster lock refreshed offline. From here live-1 does not verify the export change.
01:1x the rest of the export change (21:49–21:56: crate root, app-assembly, 7 io files) also taken from r2 in live-1.
01:2x live-1 keeps every change since r2 that is not the export change: `🔤️text-edit` and `🧩️composite-and-media` are live again, `🖥️app` is live except the download tools line, `🚪️io/🦀️.rs` is r2 plus the `publish_raster_scene`/`raster_readonly_spine` re-exports. `TextOverlay.live/revision` is no live fault (live supplies both).

## Drawing export manifest (2026-12-24)

Before a playground starts from live: check that `dwg-snapshot-objects` and `…-objects-entities` are listed in `🧿️semio/🧩️composition/🔗️conversions/🔣️.json` (targets of drawing-export), or stand outside the `# 🧩️ Capability Dependencies` region of the drawing export `Cargo.toml`. Otherwise `synchronize` removes them (E0432). Owner: `COMPLETE-THE-IMPORTER-EXPORTER-MESH-FOR-ALL-ARTIFACTS`, note left there.
