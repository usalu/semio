# Norm Feature Tests 2026-12-04

Run host: `repo test-file <🥒️.feature>` (repo-case runner: Rust adapter + independent Python oracle per triad).

| Standard | Test | Verdict | Fix |
| --- | --- | --- | --- |
| DIN V 18599 | mutate-din18599-1 | contract FAIL: 58 duplicated Examples rows (170 breaches) | fixed: deduplicated the id rows of both outlines |
| DIN 4108 | cross-checks | contract FAIL: no adapter, no id cells, unknown oracle id | open |
| DIN 16798 | cross-checks | contract FAIL: same | open |
| DIN V 18599 | cross-checks | contract FAIL: same | open |
| ISO 16757 | cross-checks | contract FAIL: same | open |
| VDI 3805 | cross-checks | contract FAIL: same | open |
| DIN 16798 | indoor-comfort | contract FAIL: no adapter() in 🐍️.py, no id cells, unknown oracle id | open |
| DIN 4108 / 16798 / 18599 / VDI 3805 | scene-<std>-1 | contract FAIL: feature declares no scenarios, no adapter | open |
