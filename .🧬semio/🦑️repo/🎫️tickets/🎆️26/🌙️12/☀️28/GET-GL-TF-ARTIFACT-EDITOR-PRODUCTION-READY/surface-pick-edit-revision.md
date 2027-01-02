# Picking after mesh edits

The component preview publishes vertex edits into reused preview geometries, marks the edited attributes for upload and swaps the owned geometry onto the rendered mesh. The large static surface picker previously keyed its hierarchy by geometry identity, draw range and groups. Once vertex coordinates moved out of a cached leaf's bounds, the accelerated ray missed a visible triangle. Index edits and replacements could leave the same stale partition.

The picker now refits the existing hierarchy when the same position attribute publishes a new version, including interleaved buffer versions. It rebuilds when position identity or count, index identity or version, or draw ranges and material groups change. Stable geometry continues to reuse one hierarchy.

The neutral fixture supplies the repeated indexed triangles and test ray. Three.js Mesh raycast independently checks hits after an in-place position edit, an in-place index edit and an equal-version index replacement, with old locations checked as well. Focused red `20270101T061939780Z-24244-481otc` missed the moved face. The full focused suite then passed nine tests and 332 assertions in `20270101T062005611Z-54940-lunpmf`. Packed browser verification is pending.

The final fixture runs the published edit sequence on packed and interleaved position attributes. All ten picking tests passed, with 353 assertions (`20270101T062202039Z-96534-4lst9k`). The canonical live React link resolved 2,637 modules with zero diagnostics (`20270101T062135004Z-62462-p35s72`).
