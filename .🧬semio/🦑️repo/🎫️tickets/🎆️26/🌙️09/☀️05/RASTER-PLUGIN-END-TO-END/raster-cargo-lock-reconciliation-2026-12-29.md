# Raster workspace Cargo lock reconciliation

The managed exact Raster dependency fetch reached Cargo and failed at `fetch --locked` with a stale `Raster/Cargo.lock` (`20261229T204611136Z-33543-x6w791`). At that point its managed archive backing had 168 of 169 Raster registry archives. The independently inspected Hub and stand-alone PSD locks had all 772 and 12 archives respectively in the managed image. The ordinary native fallback registry is separate.

The local manifest audit traversed 940 package manifests from 72 Raster workspace members. It found one missing required local dependency edge: `semio-plugin-instance-original-typing` now declares a direct path dependency on `semio-plugin-tool-machine`. The current Hub lock already records that edge and both package records already exist in Raster’s lock. The direct Raster formats-to-PSD entry and the PSD library’s dependency records were present before the repair.

Only the original-typing package’s dependency list was amended. The before and after TOML package coordinates are identical, and the single added edge is confirmed against the original-typing manifest and Hub reference. The Raster lock moved from SHA-256 `95059da75880488874b82d599f901a637e72d85af20cad4e6dae4788f250b0e4` to `b44758b6144d50c8c9fcf391b41bea7bdbd61557157e073aebe030fad418bb72` in `20261229T205122283Z-45697-prc3yj`.

The exact online managed recheck `20261229T205130416Z-46026-0we231` has reached workspace selection. The native fallback fetch is still queued under admission control. Cargo acceptance of the amended lock and the actual native product tests remain pending.

The scoped manifest audit then found no missing required edges across the same 940 reachable local manifests and 72 workspace members (`20261229T205215234Z-47739-51awlv`). Real authenticated `cargo fetch --locked` completed successfully as `20261229T205130416Z-46026-0we231`, downloading the one missing `smallvec 1.16.7` archive. The reconciled lock SHA-256 remained unchanged after the fetch. This verifies the managed dependency resolution; the separate native fallback and compilation still require admission.
