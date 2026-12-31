# Larger IFC4 STEP scan benchmark

For a wall edit, the strict IFC4 structured decoder validates the whole IFC and produces the current source model. The sparse scan still needs exact lexical offsets for the selected wall and its protected closure. In the comparison it stopped building redundant value trees for other records. It continued to verify their record identities against the validated model and advance across quoted data, binary values, comments and statement terminators with checkpoints.

The paired Bun probe `20261230T180723931Z-59724-ns035m` alternated four baseline and four candidate scans per input following warm-up. It verified exact equality of the complete parsed model and retained source positions before and after the edit, and both paths refused a malformed unrelated string.

| Controlled native IFC input | Baseline median | Candidate median |
| --- | ---: | ---: |
| 508,625-byte padded wall | 226.13 ms | 88.51 ms |
| 890,825-byte wall with 4,200 siblings | 232.405 ms | 143.745 ms |

These timings are scan-level observations on the local host under concurrent work. They do not measure app open time, geometry publication, browser cancellation or elapsed UI latency. The prototype shares a statement-boundary method with the existing IFC4.3 original-source pipeline so both callers keep consistent handling of comments and quoted delimiters. Its combined package still needs strict checking, exact browser workflow replay and the complete regression gate.
