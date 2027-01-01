# BIM World commit timing and r08 release checks

A changed frame could previously satisfy the populated World commit benchmark immediately after a new scene revision arrived, even when the canvas still reported an earlier geometry draw. The controlled probe reproduced a false 33 ms sample in run `20261231T200151893Z-94390-cqho6i`. The timing probe now waits for positive geometry drawn at the new scene revision before counting a changed frame in a populated view. It still measures an edit that clears the final geometry using the empty scene and changed pixels. The fixture covers stale receipt, current receipt and empty-scene cases.

Run `20261231T200218766Z-211-nq0fgx` passed 57 tests with 308 assertions across speed instrumentation, proof validation, the exact browser-suite snapshot and installation in an isolated Pages checkout. The updated 89-file browser-suite SHA-256 is `356446d80f81267390016f0244aaef31c625f9369ba02d3f71542e4dff40bb3c`. Actual r08 speed measurements remain pending.

The [window config fence review](bim-r08-captured-config-fence-1231.md) found an upstream document-revision check and an exact window configuration check for writes that opt into that authority. It did not establish the latter for outline WindowTransient writes. The proposed two-stage check can catch an operation captured before a configuration change but cannot distinguish a request issued under an earlier occurrence of the same view/revision after returning to that view. It also needs a mount-incarnation check. No incomplete fence was staged.

The 254 native locks are the reviewed affected set. The current resolver processes the set in order and loads its authenticated checkpoint once, before the batch. A parallel fleet result cannot be adopted by the active resolver without replacing it or changing its owned overlay. No supported no-race handoff surfaced.

Pixels-pattern `20261231T193443042Z-26546-6i1uih` and the r08 watcher `20261231T195129461Z-59362-2gr03j` remained live at 250 of 254 native workspaces. The native stage and canonical source artifacts had yet to be issued. No build was written to the Pages checkout.
