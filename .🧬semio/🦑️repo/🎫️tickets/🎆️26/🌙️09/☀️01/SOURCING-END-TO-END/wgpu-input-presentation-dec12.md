# WGPU input presentation repair

The current UiInputNode declares a string value and optional placeholder, with no idle presentation field or accessor. The independent WGPU reference input painter selects the muted placeholder when the value is empty and the normal value otherwise. The retained painter now follows the same contract while keeping its existing date, file, number formatting, and active edit branches. A scoped search found no remaining idle_presentation references under the WGPU target.

Added a retained painter regression covering a finite placeholder, muted glyphs for the empty value, and normal glyphs for typed content. The new test was not compiled or run here because application owners were active; the coordinator owns the scoped build recheck. The original Wasm diagnostics were the two missing-method calls in the retained control painter.
