# 🧱️ Build Unblock 2026-12-16

Every `repo cargo` call was refused from 2026-12-15 21:40 to 2026-12-16 02:36: the repo self-reinstall kept failing on compile errors from unrelated work-in-progress on the shared tree.

## Fixes

| Crate | Error | Fix |
| --- | --- | --- |
| `semio-framework-replica-daemon` | E0061: `report::write_status` gained `changes: &Value`, the call passed 5 args | `Epoch::bump(events)` now counts events and `Epoch::events()` exposes the total; the daemon samples it with `report::ChangeMeter` and passes the rate as `changes`; the epoch test asserts the sum |
| `semio-framework-value-native-schema` | E0425: `drive::Settlement` missing (another agent's in-progress `metadata` field) | `pub(super) type Settlement=Settle;` in `🎛️drive.rs`; the `🧭walk.rs` reader kept. An earlier removal of the field was overwritten by that agent, so the alias aligns with their design |
| `semio-os-store-one-item-publication` | E0599: `widened_demand` removed from `ArtifactStoreCanonicalOwner` by the `SealWindow` refactor while still called | trait method and impl restored as committed |
| `semio-plugin-instance-app` | E0308: `.into_pages()` dropped at `ActiveDocumentArchiveLoad::new_paged` | call restored |
| raster workspace | `semio-os-host-media-raster` inherited from a workspace that no longer declares it | explicit `path =` in the io-formats manifest |

## Observed infrastructure issues

- 🪤️ `pgrep -f <pattern>` waiters match their own shell command line and never end; wait on PIDs with `kill -0` or anchor the pattern on the binary path.
- 🧊️ The rustc wrapper's sealed TypeScript snapshot (`.cache/b/r/m/u/sealed/<hash>`) is rewritten while builds read it, producing transient "Cannot find module" failures. A seal should be written to a temporary directory and renamed atomically.
- 🚧️ One broken crate anywhere in the shared tree blocks `repo` for every agent on the machine. The installed repo should keep serving with its last good build while the reinstall fails, and edits should be compile-gated before they reach the shared tree.
- 📸️ An install snapshotting the tree mid-edit of another agent fails spuriously; retrying after the file settles succeeds.
