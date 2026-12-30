# Draw page reload waits for confirmed saves

A page-local reload request could wait indefinitely for a save acknowledgement. Repeated activation started independent save checks, and a delayed response to any one of them could trigger a later reload.

The startup controller now runs one local save check at a time with a 30-second deadline. It shows a localized saving state and retains keyboard focus on the inactive Reload button during the check. Timeout reenables Reload and requires a new successful check. The startup watchdog leaves the save state in place while it waits. The operation only bounds waiting for acknowledgement, so an underlying save can still settle safely.

- The original code dispatched all three save checks in the held-save fixture. Red run `20261230T041631596Z-91660-3cguje`.
- Mounted English and German controls initially hid the focused button after activation. Red run `20261230T041745076Z-30524-np56m0`.
- The Startup and worker suites passed 166 tests, including controller replacement and explicit save refusal. Independent Node and JSDOM passed all three new tests. Runs `20261230T041800441Z-39555-yovfnj` and `20261230T041800437Z-39557-8tx6n6`.
- A synthetic staged Vite release passed release identity, promotion, installed-byte verification and worker checks. Run `20261230T041800456Z-39556-ooaok6`. The current Draw release build and joined Chromium are still waiting for host capacity. This is not a browser run of the current production release.
