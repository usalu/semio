# Editor pick round-trip diagnostic

The md3 full native editor run still failed `pick_targets_reports_line_and_token`; the absent-font fallback alone did not establish the cause. The production picker first maps screen to world, hits an offset, and then looks up the token covering that offset. A diagnostic-only md4 stage preserves md3 and expands the failing assertion to print world and screen coordinates, hit offset, the token at byte 2, and all returned rows.

The md4 manifest SHA is `ba26046bad74168a70914fd1781e365e1de96f2b512e4135c744ccc270c5fd2a`. Its targeted Repo run `20261229T193835205Z-5991-v5ya1u` is waiting for a managed overlay. This is diagnostic evidence, not a release candidate or a passing test.
