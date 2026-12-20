# Partial Tick Publication Audit

Read-only source review; no tests or browser were run. Artifact paths below are relative to ✏️s/🔌️plugins/🀄️wfc/🗿️artifacts and each test is under 🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🛠️tools/<fill>/🧪️tests/🔬️unit/🦀️.rs.

- 🖼️bitmap, 🌡️fill: stepping_publishes_a_partial_payload_then_a_richer_one requires one nonterminal partial and permits the completed payload as its richer successor.
- 🔲️grid2d, 🪣fill; ◻️2d, 🔣️fill; 🧱️grid3d, 🪣️fill; 🧊️3d, 📑️fill: stepping_publishes_a_strictly_increasing_partial_before_the_finish filters absent tick payloads and permits one positive partial via its disjunction, so its name does not establish two increasing partials or every-tick publication. Each has a portable 🎞️partial-tick.json fixture decoded as a single normative sample.
- 🧊️3d additionally has the_incremental_ledger_equals_a_dense_scan_at_every_published_tick, a conditional accuracy law for published ticks, not proof every solver tick is published.
- The 2D and 3D preview windows have a_partial_fill_preview_differs_from_empty_and_finished; bitmap output has borrowed_preview_json_matches_existing_and_independent_oracle. These validate isolated projections, not publication frequency.

All five lack an identified test proving each qualifying collapse tick produces and exposes its corresponding partial projection. A suitable law must count actual solver collapse ticks independently, require a matching ordered publication and projection for each, and fail on missing or duplicated ticks. Whether non-collapse work turns must publish needs the intended tick contract; do not infer it from conditional samples.
