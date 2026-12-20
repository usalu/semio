# WFC Example Finished Collapse Audit

Read-only source audit, not a test execution. All example paths below are relative to `✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/`, and each is the example Rust builder `🏅️standards/🔖️1/🪆️subsets/✳️any/📚️examples/<slug>/🦀️.rs` under the named artifact. Source-level assertions do not establish that the current native build passes.

| Artifact and 13 example builder directories | Finished solver assertion in current source |
|---|---|
| 🔲️grid2d / 🚰️pipes | Example `📚️examples/🚰️pipes/🧪️tests/🧩️example/🦀️.rs`, `the_example_solves_deterministically`: no contradiction, 35 assigned, second solve identical. Interactive final payload equals native inference in fill unit `the_final_payload_matches_solve_with_job_for_pipes`. |
| 🔲️grid2d / 🏜️terrain | Example `📚️examples/🏜️terrain/🧪️tests/🧩️example/🦀️.rs`, `the_example_solves_and_respects_its_pins`: no contradiction, 64 assigned, pins preserved. Editor preview unit `a_solved_bitmap_pane_stays_inside_the_surface_budget` solves and renders 64 cells. |
| 🖼️bitmap / 🚪️rooms-16 | Host `🔨️modules/🏠️host/💡️inferences/🧪️tests/🔬️unit/🦀️.rs`, `every_output_window_of_a_solved_example_occurs_in_the_symmetry_expanded_input`: success, complete output and each output window in independently enumerated symmetry-expanded input windows; shared example outcome checks palette indices and pins. |
| 🖼️bitmap / 🌸️flowers-24 | The same host window-law and shared example outcome assertions as rooms-16. |
| 🧱️grid3d / 🧱️blocks | `📚️examples/🧪️tests/🧩️outcome/🦀️.rs`, `every_example_solves_to_its_committed_verdict`: expected satisfiability and unmasked assignment count; `every_committed_assignment_respects_the_pins_the_mask_and_the_rules` checks declared tiles, masks and pins. Interactive fill unit compares final blocks payload with native inference. |
| 🧱️grid3d / 🪠️pipes-3d | Same shared Grid3D outcome laws; host inference unit separately checks a pinned position and the pipe row. |
| ◻️2d / 🚪️two-room-corridor | `📚️examples/🧪️tests/🧩️outcome/🦀️.rs`, `every_example_solves_without_contradiction`: complete assignments and no contradiction; host inference tests also check corridor adjacency and deterministic seed. |
| ◻️2d / 🧱️wall-roof-facade-strip | Same shared WFC2D outcome law; host inference checks authored roof/wall constraints. |
| ◻️2d / 🔷️hex-ring | Same shared WFC2D outcome law; host inference expects six assignments; interactive fill unit compares terminal payload with native inference. |
| ◻️2d / 🗺️terrain-ring | Same shared WFC2D outcome law; example test separately expects six assignments and no contradiction. |
| 🧊️3d / 🚪️two-room-corridor | `📚️examples/🧪️tests/🧩️outcome/🦀️.rs`, `the_live_solve_reproduces_every_committed_assignment` compares the live terminal assignment with the committed JSON; `every_committed_assignment_is_consistent_with_its_own_spec` independently checks slots, pins, declared tiles and edge rules. |
| 🧊️3d / 🧱️wall-roof-facade-strip | Same WFC3D committed-assignment and independent graph-rule assertions. |
| 🧊️3d / 🗼️tower-stack | Same WFC3D committed-assignment and independent graph-rule assertions; interactive fill unit compares terminal payload with native inference. |

Grid2D per-example solver tests are mounted in the mask-cell cuts mirror package. Bitmap shared outcome and host inference tests are mounted in the resize-output shrinks mirror package. WFC3D and Grid3D outcome suites are mounted from their artifact root; WFC2D outcome is mounted by its inference package. Mounting is source evidence only, not a claim that those targets pass.

## Gaps

- No interactive fill-to-terminal assertion was found for Grid2D terrain, Grid3D pipes-3d, either named Bitmap example, WFC2D corridor/facade/terrain-ring, or WFC3D corridor/facade. The Bitmap interactive terminal law uses a synthetic stripes snapshot. Native batch solves are not a substitute for testing the editor publication path for every example.
- Grid3D `every_committed_assignment_respects_the_pins_the_mask_and_the_rules` does not actually inspect adjacency rules despite its name; it checks tile membership, masks and pins. Its committed fixtures check verdict and assignment count, not the exact assignment or adjacency. Grid2D example tests likewise do not provide a complete independent adjacency audit.
- Bitmap generic outcome permits contradiction, but the separate host window-law explicitly forbids contradiction for both examples and verifies all output windows. WFC2D shared law checks count and contradiction, not a committed per-slot mapping or an independent edge-rule audit for every example.
- No actual runtime result is established by this inspection. Existing Grid2D and Grid3D visible-turn trace accessors and ordered partial-payload assertions were reread and remain present in both fill modules and test files.
