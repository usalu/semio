# 3D waiting-copy projection cap

The 200-copy waiting page now reveals at most 200 additional selected waiting copies. Selection is unchanged, and selecting a single off-page copy still reveals it. During a drag, held copies have priority in the revealed set. The existing waiting-page and topology prefix remain unchanged.

Transforms using the projected group refuse more than 200 valid distinct waiting copies before either one-shot dispatch or streamed gesture capture; this prevents committing a partial selection. Placed copies do not count toward the waiting limit, and duplicate IDs count once. Direct operations that do not use the bounded projection remain available.

The scene regression uses `waiting-selection-cap.json` to check the bounded projection, single-copy reveal, and access through the final page. The editor regression checks the guard, duplicates, dispatch refusal, and fixes the overflow pick/drop test to use `scene::key_id`.

Validation: independent Python fixture arithmetic passed. Rust test execution was intentionally not started under the native memory gate. A rustfmt syntax check was attempted but the pinned nightly does not have rustfmt installed; no Rust compile or native test result is claimed.
