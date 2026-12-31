# Frames gallery fast actions

## Scope

- `✏️s/🔌️plugins/📸️remodel/🗿️artifacts/📸️remodeling/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/📷️capture/🪟️windows/🖼️frames/🦀️.rs`: publish localized per-photo `togglePhoto` action with stream and asset identity, separate from opening the photo.
- Same Frames directory: `🧪️tests/🗂️sheet/🦀️.rs` and `🧪️tests/🗂️sheet/🔣️quick-action.json`: language-neutral included/excluded and English/German producer cases, checked using serde_json.
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📐️Canvas2dHost/🗂️gallery/🟦️.tsx`: validate and display optional independent native quick-action buttons, named for their photo and large enough for touch.
- Same Canvas2dHost directory: `🧪️tests/🗂️gallery/🟦️.test.tsx`, `🔣️.json`, `🔣️.schema.json`: schema and mounted host tests for touch, Enter, Space, action identity, focus, scroll, malformed action and existing navigation. Ajv and SQLite serve as third-party oracles.
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/⚛️react/🧪️tests/🎚️config/🟦️.ts`: register only the gallery suite in the existing renderer long-test list.
- Ticket input `frames-gallery-vitest.config.mjs`: runnable focused test configuration.
- Ticket inputs `frames-gallery-browser.html`, `frames-gallery-browser.tsx`, and `frames-gallery-browser.mjs`: isolated actual-browser gallery component harness.

Grid actions do not dispatch `setFrameCursor`; the existing page and shared selection remain unchanged. No spatial or example files changed. No release installation attempted.

## Verification

- `repo tools exec node -- ./node_modules/vitest/vitest.mjs run --config <ticket>/frames-gallery-vitest.config.mjs`: **5 passed**, run `20261231T030805190Z-34173-zv5pk0`.
- `repo test-file <Canvas2dHost gallery test>`: **5 passed** using the permanent renderer configuration; snapshot `sha256:fe127935e4a9`, unchanged inputs, run `20261231T034303141Z-79046-frt9bh`. The `--level=long` invocation also passed all five, run `20261231T034116102Z-76549-kf977i` (two unrelated snapshot inputs changed). Blocker `g1-m01-182` resolved.
- `repo test-rust semio_s_artifact_remodel_remodeling_modes::editor::remodeling::modes::capture::windows::frames::component::sheet_tests::gallery_quick_actions_target_the_photo_without_changing_the_cursor`: membership is repaired, but **not run**: dependency `semio-framework-pack-json-canonical` fails with twelve borrow/lifetime errors in `🧰️framework/🔨️modules/🎒️pack/🔤️json/🛫️encode/🧭️tree/🦀️.rs` before the test binary is built. Run `20261231T031841701Z-48216-sz3efo`; blocker `g1-m01-198`.
- `repo tools exec node -- <ticket>/frames-gallery-browser.mjs`: **Chromium passed** real mounted-component ArrowRight, Tab, Enter, Space, touch tap, action identity, focus and scroll checks, run `20261231T033320170Z-66336-rl5mx9`. The harness uses minimal test CSS, not the full host/app. Firefox and WebKit could not be tested because their Playwright browser builds are not installed; this is not cross-browser proof.
- `repo typecheck --local --no-importers <gallery implementation> <gallery test>`: passed on snapshot `sha256:0b2ab25b95e8`, unchanged inputs. Five generated outputs remained stale because graph generation requires a case-sensitive filesystem; nine unrelated errors were not counted. Blocker `g1-m01-190`.
- `repo limits <Frames source> <gallery source>`: no limits exceeded; modes crate near size limits.
