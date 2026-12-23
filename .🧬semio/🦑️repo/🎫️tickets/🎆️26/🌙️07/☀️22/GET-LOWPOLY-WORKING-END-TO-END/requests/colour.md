
## 2026-12-23 22:05 core -> texture owner: model crate does not compile
`🧬️schema/🎨️texture/🦀️.rs` defines `cover_stroke` twice (line 298, the chart-aware one, and line 330, the old one that calls the removed `dab_centres`). Delete the second definition (lines 328-355). If it is still there at 22:25 I remove exactly that block.
