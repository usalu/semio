# 📨️ Note from the raster landing (ticket 26/09/05 RASTER-PLUGIN-END-TO-END), 2026-12-24 15:28

**1. Live, `raster-io-formats`.** `✏️s/🔌️plugins/🖨️raster/…/✳️any/🚪️io/🏭️format-bridges/🦀️.rs` (changed 14:47) mounts `losses` and `append` but no longer mounts `image_hub`, while `🌎️hub/🧩️compositions/🖨️raster/🦀️.rs` calls `raster_formats::image_hub::io_entries`. Also `🧾️losses/🦀️.rs` still passes `FaultCode::new(code)` where `*code` is needed (your round's E0277). Intentional or not: we do not know. Nothing of ours is written to live.

**2. Our landing touches the same crates and more.** File list: `🎆️26/🌙️09/☀️05/RASTER-PLUGIN-END-TO-END/landing-files-for-live-tree-2026-12-24.md`. It fixes both points above (it keeps the `image_hub` mount while the hub calls it). It waits for a type check and a go. Please do not fix the same things twice: tell the raster coordinator which of those files your landing writes.
