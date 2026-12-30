# Schedule identity browser acceptance

`acceptance/scenarios/82b-schedule-import.ts` is registered in the shared scenario inventory. It derives two epJSON files from the mounted neutral native fixture and uses the existing real File → Open File picker, waits for the visible `energy.import.report` warning including the exact English missing-reference or German ambiguous-reference reason, then exports native JSON and checks that precisely one valid lighting gain binds to the authored schedule ID 0, with its expected value, zone and density. Both checks are strict failures rather than pending outcomes.

The shared scenario roster and pure exported-model fixture checks pass with Bun. No browser, component build or compiler was run. A release must run this scenario against the matching published component and actual user interface; real picker support, warning visibility and the minimal fixture’s snapshot admission are not yet observed.
