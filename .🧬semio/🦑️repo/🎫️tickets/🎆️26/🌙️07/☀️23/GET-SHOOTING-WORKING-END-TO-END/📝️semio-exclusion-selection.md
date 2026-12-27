# Semio exclusion selection

The active run 20261227T001403603Z-77388-w9clwu reached execution and spent several minutes on its first selection. The selected assets task contained 38,338 file exclusions, 36,209 unique, and only three without a literal prefix. In 🔧️tools/🐙️semio/🟦️.ts the old exclusion filter tested every selected file against every compiled exclusion.

The selector now sorts the chosen files and applies each unique exclusion only to its prefix range, still calling GlobV1.match on candidates. Negated and escaped patterns use the full range to preserve their semantics. Existing sorted output remains. Language-neutral cases compare with picomatch for literals, nesting, braces, duplicates, broad patterns, negation, escapes, and ordering. The bounded 125-file / 38,338-exclusion case used 4,792,375 matcher calls before the change (run 20261227T010505462Z-76133-6ctmkq, 447 ms); the new run 20261227T010557547Z-78130-sajn9a passes with fewer than 1,000 calls (15 ms for the test). Its existing portable selection cases also pass. The independent Python selection check passed in 20261227T010614065Z-78962-vy9i53.

The active executor continued and was not restarted. This change requires a future tool seal and has not been measured in a fresh release.
