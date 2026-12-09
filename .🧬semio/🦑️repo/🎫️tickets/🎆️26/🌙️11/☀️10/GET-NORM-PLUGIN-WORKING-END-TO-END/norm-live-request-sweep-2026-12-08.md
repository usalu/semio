# Norm Live Request Sweep (2026-12-08)

`LiveRequest` is now a required argument of every norm viewer's `view_report`, `live::report` and viewport `render`/`render_with`/`render_lane`. The sweep `check --tests` over the norm root and every norm workspace found the call sites that did not pass it yet.

## Fixes

| Norm | File | Fix |
|---|---|---|
| registry live-acceptance | `📇️registry/🧬️contract/🖥️app-surface/🧪️tests/🔬️live-acceptance/🦀️.rs` | bind `let request = live();` before borrowing (E0716) |
| EN 1992 | `✏️editor/🧪️tests/📚️assets/🦀️.rs` | rename the `live` binding to `projected`, which shadowed `fn live()` (E0618) |
| DIN 16798, DIN 4108, VDI 3805, ISO 16757 | `👁️viewer/🦀️.rs` | add `LiveRequest::painting(view_state.window_id…)` before the report call |
| VDI 3805 | `👁️viewer/🪟️windows/🧊️viewport/🦀️.rs` | pass `request` through to `live::report` |
| EN 1995 | `👁️viewer/🦀️.rs` | remove the duplicate `let request` |
| EN 1993, 1994, 1995, 1996, 1998, 1999 | `👁️viewer/🎭️modes/👁️view/🪟️windows/🧊️viewport/🧪️tests/🔬️unit/🦀️.rs` | pass `&live()` (a per-test-thread request, as in EN 1992 and EN 1997) to `render`/`render_with` |

## Transient

`semio-os-store-durable-group-wire` failed once with E0425 (`ARTIFACT_CANONICAL_JSON_BULK_BYTES`) while another agent was editing `🏪️store/🧵️canonical-edit`. The constant exists, and the rerun covers it.

## Framework Octets Rollout

Another agent added `JsonWriteNode::Octets(&[u8])` in `🎒️pack/🔤️json/🎛️controlled-and-borrowed-bridge`, which writes octets as a base64 string. Three exhaustive matches did not cover the new variant yet, and the norm rebuilds failed on them (E0004).

- `🎒️pack/🔤️json/🛫️encode/🫳️borrowed/🦀️.rs` now writes octets as a quoted base64 string, one `base64_word` per 3-byte chunk, with a cancellation checkpoint for each chunk.
- `🏪️store/📜️space-history/…/📏️preflight/🫳️borrowed/🦀️.rs` refuses octets as an invariant violation, because the history source has none.
- `🗄️stdio/…/🩹️patch/📦️codec/🫳️borrowed/🦀️.rs` refuses octets, because `ArtifactCanonicalJsonNode` has no octet node.

## Logs

- `🗑️generated/coord/check-all-15.log` holds the full sweep.
- `🗑️generated/coord/check-rerun-16.log` reruns DIN 16798, VDI 3805, ISO 16757, EN 1993 and EN 1994.
- `🗑️generated/coord/check-rerun-17.log` reruns VDI 3805, ISO 16757, EN 1993 and EN 1994 after the Octets fixes.
