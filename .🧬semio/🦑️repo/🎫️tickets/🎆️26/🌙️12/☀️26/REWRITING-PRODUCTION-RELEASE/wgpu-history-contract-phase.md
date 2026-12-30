# WGPU History contract phase

The native History shortcut corpus includes platform-aware ARIA vectors and an independent jsdom / @testing-library/user-event oracle. The oracle passed all five rows on 2026-12-29. A repo test-file request did not return after more than 90 seconds and was cancelled to avoid competing with the release. The native Rust test was not built or run and was removed with the unused Rust helper.

WGPU remains unfixed: neither native fallback dispatch nor the active accessibility projection consumes the new vectors. Blocker g1-m07-986 tracks the missing owner-scoped ingress.

Files retained:
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🧪️tests/🧫️fixtures/⌨️history-key-route/🔣️.json`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/⌨️history-key-route/🟦️.ts`

## Owner and presentation boundary

The panel paint obtains its controller from DocumentState::document_controller_id, which selects the primary session. Keyboard fallback instead uses DocumentState::input_session, which may select a spawned session for the focused window. A panel-only controller therefore does not identify the keyboard owner. The projection must carry the primary panel instance/controller and the current focused input instance/controller separately, suppress or resolve its announcement when they differ, and preserve the existing dispatch precedence.

The retained engine also has distinct candidate and presented trees: Ui::tree selects the presented tree when available, while ingress advances a candidate lease. Publishing a single mutable map from the panel paint for the candidate generation would either apply future node identities to the old presented tree or lose the old mapping before presentation. The missing contract is a bounded, atomic candidate-to-presented publication and retirement of the exact lease owner, instance, controller and unique typed Activate node identities, paired with current Settings and focused-session revisions independently of guest document revision. Native AccessKit and browser dump both need that publication. No existing ingress establishing this combined ownership and revision was found. Implementing a global public-key rewrite or an input-only fallback would misrepresent another owner or leave accessibility stale.

Per the release coordinator instruction, the unused Rust helper and its unrun Rust test were removed. The language-neutral vectors and independent user-event test remain; they are preparatory and do not exercise WGPU. No product behavior was changed.
