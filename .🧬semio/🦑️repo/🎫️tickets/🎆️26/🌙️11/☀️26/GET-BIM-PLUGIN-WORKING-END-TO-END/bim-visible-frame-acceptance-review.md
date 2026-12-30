# Visible-frame acceptance review

The viewport-move scenario already compares the other viewport's pixels and checks the dragged sheet's first changed frame against its existing target. Its shared in-page speed probe previously treated a geometry revision attribute change as a visible canvas change even when its sampled pixels were identical. In a deterministic probe test the old code reported 10 ms although the first changed pixels arrived at 30 ms.

The probe now requires the sampled canvas hash to differ from the baseline before recording either first changed frame or revised frame. Revision and install checks still apply to the latter. This affects the ticket's editor-speed and acceptance measurements and does not change product code or a staged source group.

Validation: the regression failed before the one-line correction (10 versus 30 ms); after correction the speed and acceptance-gap suites passed 34 tests. Three language-neutral vectors cover delayed changed pixels, first-frame pixels and revision with no changed pixels. A separate SQLite query over those frame sequences produced the same expected answers.

This remains a sampled 256×256 canvas hash: collisions, unrelated visual changes, and changes outside sampled canvas content are limitations. It does not by itself prove the intended object moved. The existing viewport scenario separately checks the other viewport image and calls for visual review. No real candidate/browser run was performed; fresh governed evidence is needed for release.
