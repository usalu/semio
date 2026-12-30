# Detached fin, overhang and f64 area batch

`shading-area-stage.ts` combines the exact current five existing-file preimages of the previously reviewed fin/overhang stage and the origin-relative f64 area stage. It retains the live `epjson.mechanical-ventilation-unsupported` refusal and replaces the old staged absolute-f32 area call with `aperture_area`. It keeps 630/930 fin, overhang and refusal scenarios; their shared import scenario now checks both skewed and far-origin quadrilaterals through actual `decode_model`. The separate direct area witness covers both, reversed winding and a triangle. The duplicate 600 skewed integration case was removed because the 630/930 import cases perform the same assertion, preserving one coherent test boundary without changing source policy.

The exact native patch stage is `🗑️generated/shading-area`, patch SHA-256 `b6d0fd3d3836437f13255dec6664c4a74549769613d13f3487cb3687c347a2fe`. Repo's stage reader verified all live preimages, resulting images, both pinned 630/930 fixture hashes and Rust grammar (`20261230T062448416Z-73032-7saxfn`). The cfg(test) source closure passed 23 files, 232,874 bytes, 3,994 active lines of 4,000, and 13 embedded fixtures / 151,484 bytes (`20261230T062451481Z-73188-x22rrf`). Six lines of headroom is a material constraint: recheck on every shared-source change, and prefer the previously documented independent integration-target split if more native tests must join.

Independent neutral checks passed the authored 630/930 geometry with Ajv and Three.js (`20261230T062500536Z-73734-nygup5`), fourteen fin field/refusal vectors against the EnergyPlus schema (`20261230T062500533Z-73735-9afkae`), and four area vectors including f32 origin collapse (`20261230T062500533Z-73736-16jj6s`). The overhang parity fixture and schema had already passed `20261230T050602321Z-59292-btnthp`. These checks do not establish native type correctness or a simulation result.

When normal compiler capacity returns, one actual native invocation selects the three new tests:

```sh
repo stage cargo .🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️06/ENERGY-PLUGIN-END-TO-END/🗑️generated/shading-area --store=shared --configuration=prototype -- test --locked --manifest-path '✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📥️import/📦️packages/🦀️rust/Cargo.toml' --lib shading_
```

Verify `shading_bestest_fin_width_matches_energyplus_and_reimports`, `shading_fin_width_uses_host_oriented_rectangle`, and `shading_aperture_area_preserves_skew_and_far_origin` execute. A green parser and admitted closure do not prove these native tests pass. Recheck claims and exact preimages before any live landing; no product files were changed and no Cargo or browser job was launched for this draft. Full EnergyPlus execution and broader unsupported geometries remain separate work.

## Rebased after standalone area landing

The standalone f64 area and correct 630 East-window native regression were subsequently mounted; `shading-area-rebase.ts` now produces `🗑️generated/shading-rebased` against those exact postimages. It keeps the f64 helper byte-exact and retains the live mechanical-ventilation refusal. It removes the former far-origin integration ring that was not on the East host; direct translated far-origin/reversed/triangle geometry remains, and the mounted 630 East-window integration includes an explicit host-plane witness. The same skewed integration was removed from the detached shading test as redundant with the mounted case; the duplicate direct skew assertion was likewise removed in the staged test. All oriented/invalid-host assertions remain, now consolidated with the 630/930 fin/overhang test into one function rather than two.

The Repo stage reader, Rust grammar, live preimages and both fixture pins passed `20261230T071122768Z-38716-0gqlkd`; patch SHA is `b0c5591a8165fe76a178936be87f7babb372476f1e239a3a248e1c2b6f0d1306`. The actual owned source checks for import and export, production and cfg(test), passed `20261230T071204674Z-40429-7syxwo`: import production 3,439 lines, import test 3,998, export production 2,270, export test 2,679 (all maxima 4,000); fixture closure is 13 files / 151,484 bytes. Two active lines remain in the importer test boundary, so any future additions should use a separately owned integration target rather than squeezing this one. This supersedes the earlier combined stage digest and its unsafe far-origin integration case.

Once capacity is available, the single current stage command is:

```sh
repo stage cargo .🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️06/ENERGY-PLUGIN-END-TO-END/🗑️generated/shading-rebased --store=shared --configuration=prototype -- test --locked --manifest-path '✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📥️import/📦️packages/🦀️rust/Cargo.toml' --lib shading_
```

Confirm `shading_fin_roundtrip_and_geometry`, `shading_aperture_area_preserves_skew_and_far_origin`, and `shading_imported_skewed_window_uses_aperture_area` execute. No native test or broad-stage product mount was performed during this rebase.
