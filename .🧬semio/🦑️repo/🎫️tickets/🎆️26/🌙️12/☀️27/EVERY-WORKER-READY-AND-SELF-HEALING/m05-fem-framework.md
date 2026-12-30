# m05 FEM: what it needs from the framework

29 December 2026. From the texts only, nothing built. All 22 names are absent from live's `🧰️framework` and `✏️s` as words. `P` = `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin`, `F` = `🧰️framework/🔨️modules`, `S` = `…/💻️os/🔨️modules/🏪️store`. "Part" = only the lines for the name, m05's file carries more. "m05 n/k" = m05 added n lines to the file, k of them name it; "conf" = conflicts of git's three-way merge of the whole file.

| Name | Defining file | What has to be taken | Risk |
|---|---|---|---|
| `keybinding_invoke` | live: `P/🏗️builder/🧩️app/🪟️window-kinds-and-panels`, `…/🎭️surface` | **nothing**: live has it as `keybinding_with_args` (same arguments); rename FEM's call. Not m05's `📜️declaration/🪟️surface` line | low |
| `AppEntityIdentityKind`, `…Cursor`, `bytes_for_admission` | `P/📜️declaration/👁️view/🪪️operation-contexts` | Part: the enum, the admission and cursor types, two helpers (`identity_decimal`, `identity_output`); m05 144/22, conf 0 | medium (large block) |
| `ReadyForOriginalEmit` | `P/🧵️retained-command/🔖️checkpoint-and-work-contract` | the enum variant, plus every live `match` on `ArtifactCommandWorkStep`; m05 25/1, conf 0 | medium: what drives the variant was not traced |
| `ToolRunSharedWorkAdmission`, `…Release` | `P/📜️declaration/🧩️app/🛬️lifted/⏯️tool-run` (clean) | the two structs and their hooks; m05 8/2 | low |
| `linked_window_transient` | `P/📜️declaration/👁️view/🔭️artifact-view` | Part: field and reader (m05 10/7, conf 0); whoever fills it in `P/🧵️instance/🪢️members/📥️staging/🖼️render-surface` | medium |
| `ViewWindowIncarnation`, `window_incarnations`, `window_incarnation` | `F/🛂️manifest/🖼️view-model` | Part: type, field, reader (m05 87/14, conf 0). `Vec::new()` in every live literal (5 shell files in m05's list) | medium: FEM sources call the reader; someone must set it |
| `window_command_refs` | `F/🛂️manifest/🧱️app-surface/🧬️app-definition` | Part: the field (m05 8/1, conf 1) and `Default::default()` in every live literal. Readers are TypeScript (`F/🎯️action-bus`, projection types): take them only if the command panel must show FEM's groups | low to build, medium to behave |
| `World3dKey` | `F/🖱️ui/🎬️scene/📏️world3d-modelling/📐️annotation-codecs` | Part: struct and `WORLD3D_KEY_COLORS_MAX` (m05 42/7, conf 0). The `🟦️.ts` and `World3dHost/📏️modelling` edits only draw it (m05 123/2, conf 3) | low in Rust, medium in the host |
| `world3d_surface_from_borrowed_pages` | `P/🪟️window/world3d-borrowed.rs` (new) | the file, its `mod` in `P/🪟️window/🦀️.rs`, the re-export line in `P/🦀️.rs` (m05 8/1, conf 2) | medium |
| `SceneLaneIdentity` | `P/🪟️window/scene-page-owner.rs` (new) | the file and its `mod` in `P/🪟️window/🦀️.rs` | medium |
| `is_executing` | `F/🌱️value/📋️registry/🎫️requests` (clean) | one method | low |
| `stock_can_ever_supply` | `F/🧵️job/⏱️context/📒️ledger` | Part: it and `original_source_tenure_grant` (m05 10/4, conf 1). Live's `admit_supply` is close but judges by the total grant, not this tenure or a successor | medium: not a plain rename |
| `resume_native_allocation` | `F/🧵️job/⏱️context/🛫️encoding` (clean) | the two methods; m05 38/2 | low |
| `advance_fixture_clock`, `observe_turn`, `renew_stock_at_low_water` | `P/🧪️testing/🎟️caller` | tests only. Part (m05 20/7, conf 1) with `FIXTURE_CLOCK_ADVANCED_US` | low |
| `snapshot_read_census` | 8 files under `S` and `P` (window, instance, config stores) | tests only (FEM, 2 files). Needs `SnapshotReadCensus` in `F/🌱️value/📸️snapshot/🔒️registry` (clean, **missing from the needs list**) and the whole forwarding chain; live files moved much (up to 97 new lines) | high for little: leave for last |

## For FEM's library build

- Leave out the test-only rows and the `keybinding_invoke` line.
- Not in the list of 49 but needed: `P/🪟️window/🦀️.rs` (two `mod` lines).
- The dependency check follows names that live lacks. It does not see a live item whose signature m05 changed; only a compile shows that.
- The tables `joined` and `overlap` were not written: `join-overlap.py` drops the whole `overlap` table first. Conflicts above were computed in scratch files.
