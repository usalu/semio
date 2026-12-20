# WGPU Source Preflight

Two unconditional WGPU production modules are physically missing: contracts/📥️lifted/🗃️scene-state/🪣️birth.rs and Interpreter/🎯️targets/🧊️wgpu/🖱️scene-interaction/🖼️mounted-raster.rs. The frame-transaction 🧪️raster-drain-resume.rs is also missing but cfg(test), not a production blocker. The two production paths were missing on typed peers g1-m02, g1-m03, g1-m04 and g1-m10 and in exact local cuts 4d5c827e61d3 and 215be6c4f3ae; hence no peer content digest exists to justify a restore.

The raster state calls AdmittedSurfaceMapBirth for funded default/advance, readiness, transfer, and staged close. No equivalent typed map birth exists in the current tree. The generic NativeArrayBacking in 🌱️value/🧬️retained-clone/⚙️engine/📋️backing binds reserve, element initialization and release to original Work; ReadRegistryBirth in 🌱️value/🔗️read/🏗️birth composes fixed arrays and is a related pattern, not a replacement. Existing admitted-surface tests cover default-map ordering, limits and retirement, but do not cover the missing birth lifecycle.

Added the unconditional workspace value dependency to WGPU scene-canvas2d and agent-elements, and native-only value and agent-elements dependencies to shell-frame-pumps, matching their cfg-gated uses. The program-exchange suspected edge is a nested semio_plugin reexport, not a direct crate import. Python tomllib resolved and validated these manifest edges and target tables. No Cargo.lock or Cargo execution was performed; compile remains pending.


## Birth Owner Constraint

The requested backing owner requires a nonempty original Source at reservation and exact source-turn identity at every later backing action. The existing raster partial-close path calls close_original_effect_step, which explicitly opens an unsourced effect; close_original_source_effect_step is the provided sourced route. Because the backing compares its bound source to the effect source, the current partial-close path cannot retire any successfully reserved backing. The actual value package facade does export the named types; the earlier lower-source-only inspection was incorrect. A standalone owner cannot satisfy these existing callers without resolving those contract mismatches; no guessed birth implementation was added.

The separate NativeOwnedStorage and NativeSeedTemplate field plan provides source-independent, paid incremental initialization and between-source-actions release. It may support the fixed slots without guessing an original Source identity. The real mounted call site is itself absent, so its frame work grant is not established; the global maximum atomic overdraft is 256 units, insufficient proof for a whole table plus its bookkeeping. No one-shot map allocation was added.


## Draft Funded Birth and Boxed Raster Ownership

The full inline pending-raster map cannot fit the 65,536-byte root capacity grant: FIFO epochs alone occupy 128 bytes per surface, and four rejection records each include a String and two Vec headers. This yields at least 69,632 bytes on wasm32 before other fields.

A source-independent draft map birth now uses NativeOwnedStorage field templates to reserve and seed one slot or metadata field per funded turn, binds the Source issuer, transfers the exact allocated slot box, and retires partial backing through sourced paid close. Pending raster admission now has a distinct paid box allocation phase. Global and per-surface retirement retain that box through nested terminal cleanup, then release it under an explicit grant. The existing generic map is unchanged.

The neutral birth fixture agrees with an independent SQLite state oracle for no-credit, partial close and complete transfer. The existing independent SQLite map test passed (1 test, 6 assertions), and Python tomllib resolved the new dependencies. A fixture-driven Rust EffectBank lifecycle test is written but not run. The syntax-only rustc request was classified as a large Cargo admission and was canceled while waiting; no heavyweight build was started. WGPU remains blocked by the separately missing decoder and mounted-raster owners, and this draft is not yet compile-verified. Existing final empty-map retirement quotes 769 work, above the 256-unit guaranteed overdraft; its actual close-turn progress needs verification.

The draft changes are scoped to WGPU contracts scene-state/🪣️birth.rs with 🧪️birth.rs and 🧪️birth.json, contracts Cargo.toml, WGPU scene-state/🦀️.rs, pending-raster/🪪️surface.rs and pending-raster/🦀️.rs, scene-state/🧯️surface-state-and-retirement/🦀️.rs, and the raster-frame-cost fixture. Parser-owner close changes in the shared pending-raster file were supplied by the parallel owner and preserved. The 769-work final empty-map check was not weakened: no retained proof was found that would safely preserve emptiness across staged scans.
