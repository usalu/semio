# List for the first update of bem.semio-tech.com

Known points of the first site that do not hold it back. Found 24 December 2026.

1. gbXML: a `SlidingDoor` with a window type is imported as a window without a notice. Add the notice `gbxml.door.read-as-window` in `decode_opening` of `gbxml/🦀️.rs`, after the geometry check (text in English and German in energy-engine's report of 24 December).
2. Import notices: the message spells out only the first 8 and gives the rest as a number. A skipped door can be hidden in it. Show the full list.
3. gbXML: openings of a skipped surface are not named, only the surface.
4. Mesh export: a refused surface is reported without the reason, because BIM's base tree lacks `Triangulation.refusal`. Bring the reason back with the newer framework.
5. Doors: engine module, gbXML, epJSON and export files exist but no `mod` includes them. Mount them only together (see mount-plan.md); one part alone breaks the build.
6. A refused undo shows no notice (BIM's guest halves were left out).
7. Build tool: the lane rule of blocker g1-m15-451 (unit-locks-lane-rule.md).
8. Size of the first visit: 37.8 MB with BIM's component as a stand-in, to be measured with ours.
9. SQLite: by reading, the registered original snapshot has no SQLite snapshot codec, and the SQLite snapshot test does not compile (compile-read-build5.md). Check whether any user function needs it.
10. Large crates: split energy-model-snapshot-state (2.9 GB peak) by snapshot-state-split.md; energy-model-mutations (3.4 GB) and energy-model-snapshot (2.1 GB) need a plan of their own.
11. Host disk: `repo cache gc` wants 41 GiB free; below it deletes compiled units. keep-units.py is a stopgap; remove ~/.frz/energy-units after delivery.
12. Build tool: every new build lane recompiles the plugin side (about 450 units, 50 minutes). `wit-bindgen-rust-macro` puts its `OUT_DIR` into the compiled macro (`build.rs:3-4`, `src/lib.rs:263`, `env!("DEBUG_OUTPUT_DIR")`), so the unit cache keys it on every root path, lane included, and everything above it misses. Fix in the unit cache: give rustc a stable, content-addressed `OUT_DIR` below the cache and point rustc-env values under `OUT_DIR` there. A remap flag does not change `env!` values; a fixed lane name alone does not help, because the key also holds the workspace root. No supported option sets the lane id: it is a digest of root, manifest, arguments and toolchain, so only a repeat from the same snapshot root gets the same lane (and `component-start.sh` removes the old one, which is not needed for that).
