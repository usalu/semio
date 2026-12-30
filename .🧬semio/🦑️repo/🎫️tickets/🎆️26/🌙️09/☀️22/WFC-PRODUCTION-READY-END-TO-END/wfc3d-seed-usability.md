# WFC3D numeric seed action

The WFC3D graph window exposes a numeric change-seed form. Its action bridge previously cast any nonnegative finite float directly to u64: 1.5 became 1 and out-of-range numbers saturated. The snapshot schema requires an integer; silent alteration also defeats the documented repeatability of a seed. Since the form transports a floating-point number, the bridge now accepts only nonnegative safe integers up to 9007199254740991, and returns a specific English/German localized refusal for other finite numbers. The snapshot storage schema and existing document values are unchanged. Missing/non-numeric inputs continue through the existing required-argument refusal.

Changed repository-relative paths, under `✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/`:

- `🔗️graph-view-and-editor/🦀️.rs`
- `🧪️tests/🔬️unit/🦀️.rs`
- `🧪️tests/🧫️fixtures/🌱️seed.json`

The language-neutral fixture covers ordinary seeds, fractions, negatives, and both sides of the safe integer boundary. SQLite independently checks the seven expected results (`20261227T070501231Z-51186-4vq2zd`). The Rust test exercises the actual action bridge and bilingual notice, but was not compiled or run while the release compiler is active. The actual normalized dual-target test source closure passed 124 records (`20261227T070548319Z-53481-lwbnwb`), and the three WASI production owners remain within source boundaries (`20261227T070548358Z-53482-vg8o3x`). This postdates sealed release cut e9b1a1623f79 and requires a later cut to ship.

The prior narrow-display audit found and fixed Grid3D rule corruption separately; source inspection confirms the old claims that WFC3D lacks z/depth, forbidden rules, and selectable preview are obsolete. No browser, keyboard, corrupt-file, or full accessibility acceptance was performed in this bounded audit.
