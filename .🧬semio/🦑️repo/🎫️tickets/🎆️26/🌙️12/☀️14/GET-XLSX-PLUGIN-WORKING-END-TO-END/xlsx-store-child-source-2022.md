# Store child module source verification

At 20:19 UTC native source `914173b02c3c9cfb9af47bdfd42c3f3fba05ed3837399cb96cc232fa66c5e944` reached `semio-os-store-child`. Rust failed while resolving its direct `🔎️borrow/🦀️.rs` module. The declaration, helper and unit test are owned by `🏪️store/🪆️child`. The current local source had the same parent bytes as native source and lacked its newly declared children. The native run was retired after the first actual diagnostic because its other selectors share this unconditional transitive error.

The browser capture completed successfully and emitted `df021b6ea95ba9bb059cffe61f93c1d8d960f4d85c4175c48f0b86a1a2ded1a4`. Its sealed lockfile passed locked offline metadata with Hub 410 members and Puzzle 5. All 11 renderer, graph, Canvas and font inputs matched. The byte readback matched 111 of 112 checked inputs. The difference was the successful private `🌎️hub/Cargo.lock` settlement during capture. The Rust module preflight independently found the same unconditional Store failure in that immutable source. That prevents a release build from this receipt. The source hold was released.

- `20261229T202004269Z-41001-kebivz` compared exact live, native and browser parents and demonstrated the missing production child on all three.
- `20261229T202036223Z-45258-64661j` examined 3,819 Rust source files and 2,831 direct module edges in Store, plugin and XLSX. It found two missing Store child modules and the missing XLSX theme unit test module.
- Browser renderer and dependency readbacks completed in `20261229T201908699Z-30183-h9gt55` and `20261229T201942127Z-37616-v9xo21`.
- Runtime source restoration is tracked as `g1-m11-1050`. The preflight is [xlsx-rust-module-preflight.ts](./xlsx-rust-module-preflight.ts).
