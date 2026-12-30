# Save checks before scheduling a Draw update

The update notice now immediately shows that Draw is checking open tabs. The busy state hides the repeat action until the waiting worker replies or activation starts. If tab discovery fails or either discovery or save acknowledgements stall, Draw shows a specific Retry action. An explicit negative save response still asks the user to finish saving drawings.

The waiting worker applies its existing 30-second budget to the whole tab check. The check fails without activation when tab discovery stalls or an acknowledgement never arrives. Expired work does not message tabs found late. Active acknowledgement ports are closed at cleanup, and a new request can retry. Activation still requires all tabs discovered within application scope to acknowledge the save check.

## Verification

- Before the change the DOM-backed action stayed idle, staged tab discovery never completed, and a missing acknowledgement was reported as an ordinary failed save (`20261230T031250212Z-24164-60c34c`).
- Full boot and service worker tests passed 137/137 in `20261230T031316136Z-40448-0oqkcm`. The neutral fixtures exercise the application update notice in JSDOM and the staged worker through real message channels for both stalled phases, a late discovery, and a successful retry.
- Controlled stage, digest-pinned promotion, and installed-byte verification passed in `20261230T031316057Z-40449-x99gq2`. This used a fixture. The fresh production candidate and on-device upgrade remain unverified.

The native, frontend, and Chromium runs were live in their original sessions. The host at 03:14 UTC showed −1177 MB admission headroom. New fleet source still does not declare collection of the receipt-bound Vite and component outputs. [Fleet route audit](canonical-producers-fleet-route-dec30.md)
