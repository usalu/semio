# Window resource range recovery

Managed reactor check 0005 reached the window transient crate, whose active paged scene carrier calls `WindowResourcePage::text_range`. The current shared window resource owner only had `text(&str)`. The shared implementation now selects a byte range from the exact declared extent and a UTF-8 boundary predicate. The contiguous `text` entry delegates to the same range calculation, and the paged carrier uses it without flattening the source. It checks valid one-based page identity, exact extent and a real scalar boundary within the bounded UTF-8 lookback.

The existing shared multibyte test now checks the exact two byte ranges, missing character boundaries and mismatched source sizes alongside its existing sequence and digest laws. The independent Node TextDecoder oracle passed in `20261213T094209114Z-59111-mqzfbf`; Rust parsing passed in `20261213T094209121Z-59110-3r5vq7`. The active editor check can type-check the repaired owner. The scoped Rust resource laws and reactor control-frame runtime tests remain unrun after this change.

## Separate Browser Materialization Observation

The current Rust paged writer addresses source-side whole-payload flattening. Separately, the inspected browser scene-lane path materializes strings: `🧰️framework/🔨️modules/🖱️ui/🧬️contract/🚚️window-resource/🟦️.ts:67–71` joins accepted page chunks for a segment, and `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/🚚️surface-scene-lanes/📥️resources/🟦️.ts:50–59` joins verified segments into lane text. This is a separate browser-path performance measurement candidate, not a finding about every Web path or a defect established by the current repair. No browser source was changed or measured.
