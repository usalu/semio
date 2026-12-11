# Portable Sourcing Runner

The managed acceptance entry launches the current Bun executable directly. The shared TypeScript runner retains suite order, capacity grants, output layout, activation boundaries and verdict checks. The retained shell input delegates to that runner. Full runs discard inherited `STEPS`; explicit selections preserve it.

The independent JSON fixture and Bun tests check suite arguments, environment and artifact paths for full and targeted runs, and exercise strict selection, exclusive summaries and unknown-suite exits. The test first failed because the runner did not exist, then passed after implementation. No browser or heavy build was run. Native Windows execution was not available in this environment.

## Inherited supervisor CPU

The managed owner and watcher inherit the same native 4,096 MiB, one-core retained grant. A nested suite requesting two cores would be refused when borrowing it. The portable runner now reads the existing schema-validated host capacity plan and caps its normal two-core suite request to that plan. It continues to submit each suite to native capacity admission, which verifies that the exact request fits its actual inherited grant. Standalone execution retains two cores. The one-core argument case reproduced the failure before the change, then passed with the standalone and four-core cases. Both focused tests passed with 53 assertions. A native Windows run and a mounted acceptance run are still pending.
