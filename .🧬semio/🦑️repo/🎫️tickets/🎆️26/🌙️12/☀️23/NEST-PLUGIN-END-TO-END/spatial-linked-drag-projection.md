# Compact linked drag projection

For placed drags whose selected copies are all linked parts and whose targets contain no linked mesh, the first tick retains each selected body's exact projected bounds and offset (nine numbers and a staged flag per copy). Subsequent ticks skip the child mesh capture and reuse those bounds; the existing child identity, linked-reference and placement baseline checks remain in force. Release still resolves the full typed child geometry for exact candidate verification.

If a target's scene offset changes, the fast projection refuses reuse and the tick falls back to fresh captured geometry; this avoids floating-point reassociation at boundaries. Waiting copies, mixed selections and layouts with linked targets retain the original capture path. The optimization does not claim a measured latency improvement.

The language-neutral fixture and independent SQLite/source checks pass. An isolated stable-Rust harness extracted the actual `projected_bodies` helper and passed unchanged-offset, changed-offset and malformed-length cases. A native retained-tool test compares cached and full move/rotation projections and checks the fallback, but has not been run; no full native build was started.
