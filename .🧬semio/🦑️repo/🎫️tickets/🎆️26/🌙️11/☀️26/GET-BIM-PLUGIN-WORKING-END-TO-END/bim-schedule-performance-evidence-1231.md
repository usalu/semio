# BIM schedule performance evidence

The schedule speed probe previously accepted any DOM mutation inside the schedule catalog as a displayed schedule. In red run `20261231T195502857Z-5707-1dykfs`, an unrelated catalog mutation returned a 33 ms sample. The probe now identifies the mounted table by its changed column headings and the absence of the catalog actions and preset rows. It rechecks that visible result at the measured frame and disconnects its observer when the result arrives or the deadline expires.

The speed verifier previously accepted a schedule count and a percentile without a raw measurement. Red run `20261231T195613414Z-20831-8uly8w` showed that a forged percentile passed. The verifier now requires a finite raw schedule observation, derives the percentile from the sample, and checks whether a missing observation was an allowed empty-model skip. This preserves the report-only policy for schedule latency. Candidate speed verification also resolves the BIM component receipt through the canonical release route, allowing descriptor tree order to vary.

Run `20261231T195638346Z-25913-04ronp` passed 54 tests with 296 assertions across the serialized speed probe, speed proof, browser-suite snapshot and isolated accepted Pages install. The 89-file authored browser-suite SHA-256 is `af6c88abd61a78a13952e7ce43281e4fbf4413b497a97194eb873ad2c04d5c06`. These checks validate the evidence mechanism. Production timing on the candidate remains pending.

Pixels-pattern `20261231T193443042Z-26546-6i1uih` and the r08 release continuation `20261231T195129461Z-59362-2gr03j` remained live at 19:56 UTC. The resolver is at workspace 250 of 254, and the native stage and canonical source artifacts had yet to be issued. No build was written to the Pages checkout.

## Current World frame requirement

The opening benchmark previously could count a changed background after a fixture commit while the World canvas still carried the previous geometry-draw receipt. A controlled browser-probe fixture reproduced the false early timestamp in `20261231T195817677Z-47889-x9sthh`: Plan was ready at 30 ms and World was credited at 20 ms although its current geometry draw arrived at 30 ms. The World opening sample now requires a positive draw on a nonempty canvas with the current scene revision before counting its changed pixels. The empty fixture retains its non-geometry readiness check.

Run `20261231T195831152Z-50767-y6gj2l` passed 54 tests with 296 assertions across the serialized speed probe, speed proof, browser-suite snapshot and isolated Pages installation. The updated 89-file browser-suite identity is `01f122c69ae38f1276c849b7d697916e65f039c0b491477bb730fec544b0c02c`. Actual r08 browser timings remain pending.

## Open interaction issues

- [Initial Schedule Place preview](bim-schedule-place-preview-1958.md). Its fixed ghost height can disagree with the committed table height. An empty standard schedule illustrates the mismatch at 25 mm in preview versus 7.75 mm on placement. Existing prepared Sheet data covers viewports that have already been placed. The first-placement path still needs prepared, cancellable layout measurement that both preview and commit can use.
- [Outline patch ownership](bim-r08-window-patch-authority-audit-1231.md). The host verifies document generation and addressed window ID and kind when it applies a transient. It retries against the refreshed root generation, which is not an authoritative active-anchor or mount epoch. The observed cross-anchor paging race remains open. No speculative ownership change was staged.
- Independent readback verified that the r08 MEP fixture is next to the file reached by the Rust test mirror's path attribute and uses declared dependencies and existing Rig APIs. The projected fixture path is 175 UTF-16 units. This inspection does not replace compiling or running the test.

At 19:59 UTC the resolver and r08 watcher were verified live at workspace 250 of 254. Pixels-pattern was still awaiting memory and swap admission. No canonical source or build was available to install.
