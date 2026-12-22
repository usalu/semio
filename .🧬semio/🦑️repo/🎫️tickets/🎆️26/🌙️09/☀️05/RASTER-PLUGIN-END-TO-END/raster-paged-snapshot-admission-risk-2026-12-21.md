# Raster Paged Snapshot Admission Risk

Both Raster Editor and Viewer select RasterSnapshot. Its ArtifactStoreSnapshot implementation in 🚪️io/💾️binary/📸️snapshot/🦀️.rs supplies reference and SQLite codecs only; it has no paged_snapshot_birth_demand or admit_paged_snapshot override. The store trait defaults refuse UnsupportedOwner. No matching overrides were found in Raster or framework base modules.

PagedArchiveParent::new initializes receiver to None, and from_command delegates to it. Once Pack hashing completes, advance calls P::paged_snapshot_birth_demand and then P::admit_paged_snapshot. Maintenance-ladder exempts command-backed parents from the folder witness check, but still invokes advance for an unready receiver, supplying inline Pack for command backing. Thus the command witness exemption does not bypass typed paged admission. This is a source-level risk, not an observed subsequent runtime outcome; no build was started.
