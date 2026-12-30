# Simulated edition worker cleanup

The ticket-only ifc-edition-probe-worker.test.ts stub now retains the scheduled real-handler promises, checks termination before invoking the captured handler, suppresses deliveries to closed stubs, and waits for every owned handler before restoring global Worker and postMessage. Waiting is bounded at 10 seconds and fails visibly if the real handler does not settle. The cancellation scenario also starts a fresh detection only after settling and verifies its successful result, so the real worker busy flag cannot silently leak into the next test under the exercised path.

The combined unit-only Bun run included exactly ifc-early-worker-utf8.test.ts, ifc-edition-probe-worker.test.ts, ifc-earlier-description-worker.test.ts and ifc-earlier-object-type-worker.test.ts against the current ordinary prototype path. Receipt 20261228T164122538Z-10045-417cyp: 13 pass, 0 fail, 144 assertions. No browser, source-worker browser test, production write or build was run. Fresh Warden before the run was calm with available 4,334 MB and floor 3,276 MB.

The first command 20261228T164106545Z-9704-13fdlz was rejected by the repo test guard before Bun ran because its relative operands lacked ./; the corrected run above passed. The timeout is a test failure, not proof of cleanup when a handler is permanently hung.
