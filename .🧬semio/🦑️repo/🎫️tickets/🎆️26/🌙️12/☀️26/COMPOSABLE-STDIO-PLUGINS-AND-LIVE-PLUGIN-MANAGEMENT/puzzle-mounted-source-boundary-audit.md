# Puzzle mounted source boundaries

The static normal dependency scan receipt 20261229T181441513Z-74811-kcxkdv includes these three package identities in the Puzzle component closure. The default-feature WASI scan 20261229T181450232Z-77216-k25eiz measured:

| Package | Bytes | Files | Active lines |
| --- | ---: | ---: | ---: |
| semio-s-artifact-puzzle-2d-mutations | 433707 | 35 | 5713 |
| semio-s-artifact-puzzle-2d-text-inverse | 308591 | 27 | 4378 |
| semio-s-artifact-puzzle-5d-puzzle5d | 409075 | 24 | 6172 |

None has an exact unit identity override in caching sourceBoundary.unitLimits or a manifest boundary table. Each library resolves to the default 262144 bytes, 32 files and 4000 active lines. The scan defers compiler-generated sources, uses default features and is not an exact Cargo selected-unit admission.

Despite its physical location under snapshot tests, 2d-mutations is a normal dependency of the 2d v1 aggregate, editor interaction, editor retained, and text-inverse; its source closure mounts mutation preparation, retained operations, and codecs. The existing literal-id-inverse owner depends on that aggregate, so reexporting it from the aggregate would create a direct cycle. The 2d text-inverse owner includes import/export serializers, recorder and kit; it is consumed by 2d v1, interaction, retained and the 2d artifact aggregate.

The 5d editor aggregate is consumed by 5d v1 and the 5d artifact aggregate. Its snapshot-import geometry catalog subsystem at ✏️editor/🖌️session/📥️snapshot-import/🧬️geometry/🦀️.rs is a cohesive lower-owner candidate: root plus native, owner, media, projection and merge files total approximately 90 KB. It has no direct app or editor reference; its one parent dependency is the semantic item budget, which should be supplied explicitly. Document-records and mutation providers have no direct dependency on the 5d editor aggregate. Verify the complete transitive dependency graph, source closure, visibility and behavioral tests before extraction. This candidate alone cannot cover the aggregate byte deficit of approximately 147 KB. No product files were changed and no release admission was claimed.
