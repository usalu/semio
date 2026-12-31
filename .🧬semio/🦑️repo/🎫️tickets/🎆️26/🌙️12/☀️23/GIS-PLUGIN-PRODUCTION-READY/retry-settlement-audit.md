# GIS retry settlement audit

Run `20261231T155550125Z-40686-ttsqiv` recorded attempt `wM1oPR6` failing only on compiler-admission tempfail, followed by a retry. Attempt `wk09jn6` staged one component with 11 stage runs and zero failures, yet the outer run exited 1 with the first attempt’s error. Publication and outer command settlement are separate observations.

The live `captureComponentProductLeaseTaskV1` carries the current contained resource attempt across a previously captured AsyncLocalStorage lease context; the retained source snapshot lacks this change. Its focused existing test exercises a failed first attempt, successful second attempt, and an open parent. This is a plausible owner-boundary fix; the run log alone does not establish that it was the only cause.

A `repo test-file` invocation was canceled (exit 130) when it began capturing a source snapshot under host pressure. The test has not been verified by this audit. No source was changed.

The focused live Bun test passed in run `20261231T182206883Z-89663-7c6363`, showing that the failed first attempt leaves the captured parent usable for a successful second attempt and later work. The passing test covers the mechanism that the held build lacked.
