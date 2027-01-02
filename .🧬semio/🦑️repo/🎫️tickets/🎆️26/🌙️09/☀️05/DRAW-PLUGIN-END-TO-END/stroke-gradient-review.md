# Stroke gradient review

- The journey's gradient-target key matches the inspector select; stroke type changes fit the linear axis to local shape bounds, making the untransformed rectangle's left midpoint the start handle. Stops are offset from the axis during hit testing.
- All Rust `preview.gradient` references in Draw use the three-element tuple. Canvas preview clones the live stroke for centered geometry and recolors contiguous same-ID filled outline nodes; the source includes a decorated-outline test.
- Commit revalidates the captured path, layer identity, visibility, lock, world matrix and paint. It clones the live stroke before replacing paint, preserving unrelated concurrent stroke fields.
- No definite further defect was established by this static review. No build or browser test was run.
