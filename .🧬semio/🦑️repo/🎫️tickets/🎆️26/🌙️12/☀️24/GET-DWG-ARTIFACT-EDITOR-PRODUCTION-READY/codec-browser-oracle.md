# 🔮 Browser DWG round-trip oracle

The optional test reads `seed.dwg` and `edited.dwg` from the directory in `SEMIO_DWG_ROUND_TRIP_DIR`. The browser authors one line before saving the seed. The seed must contain at least one line. The edited file must contain all seed line geometry plus exactly one nondegenerate line. Both are parsed independently with acadrust; the edited file must have an AC1024 header. Geometry is compared at 1e-6 precision as a multiset. The browser test writes both files when the same environment variable is set.

Run after generating the two files:

```sh
SEMIO_DWG_ROUND_TRIP_DIR="<absolute ticket generated directory>" repo test-rust -- semio_s_artifact_stdio_dwg_write::standards::v_ac1024::subsets::any::io::export::component::acadrust_oracle_tests::browser_round_trip_preserves_lines_and_adds_one
```

Without the environment variable the test returns without reading files. Test execution is pending.

## Required release verification

The Pages launcher invokes the oracle through `verify-dwg-fixtures.mjs`, which binds the fixture directory and the required receipt to that browser run. The browser produces the seeded and edited drawings and a reopened screenshot, then edits the architectural drawing. The verifier runs the native opaque-graphic and typed-proxy fixture tests, the remaining browser cases and the independent geometry oracle. It requires the exact `acadrust-verified` receipt before final proof or publication. The standalone command above runs the independent oracle against the supplied drawings.

The configured acadrust 0.5.5 registry source matches the inspected native calls and exact test selectors. Its architectural entity roster includes block-definition entities, so that count is not directly comparable to LibreDWG's model-space result. [Independent verifier source check](dwg-acadrust-verifier-source-check.md)
