# R337 depth cancellation recovery

R336's authenticated app reproduced an inspector retry failure after cancellation of a real delayed worker response. The first retry could reopen the retained worker and then reject the new worker's revision namespace before issuing the read. The retry left an empty readout. [Browser reproduction](ifc-depth-inspection-cancel-browser.test.ts) `20261230T162000151Z-60182-tyne5q`.

R337 checks the previously acknowledged revision before replay, sends the read or depth preparation to the replacement worker using its current revision, and checks that revision again before publication. The app binds the result to the same selection, source, preview and acknowledged worker revision. A stale input or rejected acknowledgement stays refused.

Two independent builds authenticated all ten assets, 6,855,801 bytes, manifest `b05531ca58c974ffa709be54f5f47c0705ba61e81e32c5a287fa809f16c7c627` in `20261230T162052147Z-62198-tom80b`. Strict two-file TypeScript passed `20261230T162044941Z-61897-e5j2zv`. The guarded plan is `3204815e17b777b48d2d11139bada87d24306f5432261642f7efff14acbf2e28`.

Exact Chromium passed five cases and 32 assertions in `20261230T162052544Z-62213-p154l5`. The expanded Chromium test passed eight assertions in `20261230T162107049Z-62776-huu1cr`, including discarding the late response, immediate Retry, immediate depth edit after another cancellation, original native bytes before edit, and exact Undo afterward.

Actual system WebKit passed the authentic-source-derived millimetre fixture and exact native history `20261230T162243778Z-66477-ibvdnq`. The real offline handoff from the staged R335 checkout, including a new millimetre draft and its restored raster, passed `20261230T162243458Z-66478-vqx8ui`.

R336 passed all 637 cases and 24,538 assertions across 361 files in `20261230T162537193Z-72645-nbmv8i`. R337 ordinary installation `20261230T162545047Z-72874-rud2m7` reproduced the authenticated build in `20261230T162550587Z-73065-fg6qmd`. The exact no-retry sweep passed all 638 cases and 24,546 assertions across 362 files. Aggregate `20261230T164045923Z-5505-odxr8o` verified all 14 slices from `20261230T162550806Z-73072-1qe64w`. The user’s Pages checkout received R337 in `20261230T164052413Z-5737-bmwbnb`; all ten installed assets independently verified in `20261230T164126712Z-6825-8b8vvj`. Exact installed Chromium passed six cases and 70 assertions in `20261230T164117934Z-6594-aqh2ol`.
