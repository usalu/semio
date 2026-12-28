# GIS companion release source admission

The live catalog host uses app channel 27. The existing GIS and Stdio descriptors carry channel 25, and GIS declares Stdio as a runtime dependency. A current host-based deployment needs products and descriptors for both components. The old Pages build continues to use its verified matching host and GIS artifact.

The repository's source counter, run with modeled release WASI configuration and filtered through the Stdio component's Cargo lock dependency graph, identified these candidates. A real release uses Cargo's selected features and any authored unit policy, so the measurements are an early check.

| Package | Modeled files / bytes / lines | Existing unit policy files / bytes / lines | Result |
| --- | --- | --- | --- |
| DWG read records | 7 / 243,289 / 4,540 | 32 / 262,144 / 5,248 | Under limits |
| DWG edits | 11 / 217,011 / 4,389 | 32 / 262,144 / 4,000 | Over line limit |
| DWG editor | 30 / 379,893 / 6,510 | 32 / 262,144 / 4,000 | Over byte and line limits |
| XLSX calculation | 64 / 499,471 / 9,512 | 72 / 589,824 / 11,264 | Under limits |
| XLSX vocabulary | 24 / 217,965 / 4,286 | 32 / 262,144 / 4,608 | Under limits |
| XLSX mutations | 31 / 290,415 / 4,172 | 36 / 327,680 / 4,608 | Under limits |

The exact authored library limits are in the workspace caching policy. The initial preliminary check applied only the default limits. After checking the unit-specific policy, stopped the calculator and DWG read-records refactor attempts before they changed source and removed my draft vocabulary extraction and its two lock changes. The restore operations preserved concurrently edited lock entries. The DWG edit foundation and editor domain splits are now in the shared tree. The modeled DWG edit production closure measured 10 files, 199,019 bytes and 3,898 lines. The editor measured 16 files, 243,244 bytes and 3,768 lines. Their browser release is queued for exact admission and compilation. [DWG edits](../dwg-source-boundary.md) and [DWG editor](DWG-EDITOR-SPLIT.md). The current GIS-only dependency closure does not require the DWG editor or edits crates.
