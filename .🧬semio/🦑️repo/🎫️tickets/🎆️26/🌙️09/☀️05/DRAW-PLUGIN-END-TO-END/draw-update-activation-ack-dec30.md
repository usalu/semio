# Draw can retry a lost browser activation acknowledgement

The waiting worker already bounded discovery and save checks, but then waited for the browser to acknowledge the activation request. If that promise stalled, every later update attempt joined the stranded operation. This could happen even after the tab displayed its own retry control.

The worker now bounds its wait for activation acknowledgement at four seconds after the tabs confirm their saves. A failure returns a request-scoped response with distinct English and German copy. A retry runs the save checks again. The worker does not claim that a missing acknowledgement can cancel an activation request already handed to the browser.

- The original worker reached the held browser activation method without a deadline. Red run `20261230T050213772Z-81023-shcfsh`.
- Independent Node ran the worker activation fixture and mounted request ownership fixture, proving that a retry finishes while the first acknowledgement is held and that the correct notice is shown. Both passed in `20261230T050241078Z-95382-8u5shy`.
- All 186 Bun startup and worker tests passed in `20261230T050318624Z-15028-8xr0s5`. The current synthetic Vite package passed exact release identity, digest-pinned promotion, installed-byte verification and packaged boot/worker recovery in `20261230T050241074Z-95383-uxr1z7`.
- The production Draw build and browser remain in admission. The [missing shared geometry port audit](draw-missing-solid-cut-port-dec30.md) found no authoritative browser adapter to recover. The host currently imports a solid-subtraction adapter, and the available edge payload does not represent a complete solid. The attempted read-only fleet listing timed out without providing source.
