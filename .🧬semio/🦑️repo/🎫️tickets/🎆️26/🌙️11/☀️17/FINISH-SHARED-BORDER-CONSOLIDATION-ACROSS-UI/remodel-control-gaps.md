# Remodel control borders

The active reconstruction preset row, import and measurement action rows, and paginated gallery navigation authored small stack gaps. The interpreter passes that stack gap to CSS, separating neighboring controls in the shared border row. Removed those gaps; wrapping and existing actions remain unchanged. The retained UI receives the same zero-gap layout contract.

The existing run-view language-neutral fixture now records the preset row gap, wrapping and minimum control count. Its Rust test examines the actual ready-state authored node and uses serde JSON serialization to compare the gap to the fixture. The three touched sources were checked for remaining small authored stack gaps, and the fixture parsed successfully.

The targeted cargo test preset_buttons_share_their_row_border in package semio-s-artifact-remodel-remodeling-editor is waiting for machine capacity; no compiled test result or screenshot is claimed. Existing shared-border renderer coverage remains responsible for border geometry and wrapping.
