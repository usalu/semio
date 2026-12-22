# Process3d edit-store config mutations

WASI `wHHyN73` on source `9c911fe92a00` reported three E0004 non-exhaustive matches in `process3d-edit-store`: the retained mutation byte bound, inverse selection and post-state application did not cover `SetIsolated` and `AddContributions`.

The preparation owner now counts isolated-piece UTF-8 bytes in both the mutation and retained config, applies or clears isolation and inverses to the base value. It charges an added contributions unit under the same contributions envelope as the initial set, uses the config owner’s `extend_contributions_json` for the post-state, and inverses to the previous full contributions string. A combined appended contributions value above its dedicated retained ceiling is rejected. Existing overall base/post retained limits remain in force.

Added schema-backed mutation fixtures and Rust tests comparing each prepared post-state and inverse to the config owner’s `ColdMutation` implementation, plus retained-limit/UTF-8 tests. An independent Python SQLite JSON oracle checked the five fixture post-states (`20261221T055438232Z-29417-go6ox1`). The real WASI build supplied the red E0004 evidence; the Rust tests and corrected source have not been compiled, because no competing compiler was started.

Current SHA-256 values:

- `✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📬️store-preparation/🦀️.rs` — `78ad274087c55caca9a7d2298aa2141eed70a00c8f791b03db73bbed4ca393e4`
- `✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📬️store-preparation/🧪️tests/🦀️.rs` — `eb2e9fcb3030d3881b469ebc84e37c6251171b84d6f0ffca6bae30fcfc02fd64`
- `✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📬️store-preparation/🧪️tests/🔣️.json` — `64f0a3bd4f8db90adccb70ba03748c247e622cb3566815b488ca6a06e2c42593`
