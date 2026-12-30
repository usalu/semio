# IFC editor R238 release evidence

R238 is staged and independently byte-verified in the local Pages checkout. The eight payloads total 6,563,843 bytes with inventory `1e2ca7128da7a59cb341b678fb76cde861dd18cf64fe46b8a799517fc474de0d`. The user retains commit and push. The runnable proof met the December 27 milestone at 04:26 Europe/Berlin.

Stock Chromium reproduced a keyboard focus loss while preparing the selected reinforcing directrix. Pressing Space on the actual button moved focus to the document body when the asynchronous command set the control's native disabled state. The corrected button remains focusable while it exposes the temporary unavailable state through `aria-disabled`. Its command handler refuses additional activation during the existing operation. Cancellation and focus movement retain the normal operation controls. Mouse and keyboard can toggle the completed preview.

| Verification | Runs |
| --- | --- |
| Exact R237 keyboard focus-loss reproduction | `20261229T200459872Z-78662-bsqsou` |
| Exact R238 keyboard and Axe at 390 and 1280 px in English and German | `20261229T200832844Z-84237-iobdj4` |
| Exact R238 Chromium directrix, operation cancel, viewport Stop and IFC2x3 measure, 4 tests and 48 assertions | `20261229T200832844Z-84238-6uibpy` |
| Strict TypeScript on composed build and independently matching builds | `20261229T200807880Z-83626-l3gggg`, `20261229T200922266Z-85597-y7bg1g` |
| Guarded install, ordinary build, ordinary TypeScript and independent byte match | `20261229T200929369Z-85775-hv3z2w`, `20261229T200929478Z-85782-imajct`, `20261229T200929489Z-85781-jz0zlg`, `20261229T200936749Z-85977-oj6qrg` |
| Stage and independent installed byte match | `20261229T200943051Z-86198-ipaks9`, `20261229T200943229Z-86204-kqlmqx` |

The exact R238 Chromium sweep passed 160 tests and 1,634 assertions across 127 files in `20261229T200929480Z-85780-fdv2de`. Independent receipt validation passed in `20261229T201350803Z-16279-ckz6x6` against case inventory `f07687d9301a3e4ea3e9319da6589282ecd5a32a73e3b2b0820482f0e0b564b4`. Stock Firefox BiDi delivered native key events but no synthesized click for both application and fresh native buttons. [Browser activation audit](ifc-firefox-activation-audit.md). R237 passed its full 160-test sweep, and stock Firefox verified its painted reinforcing preview and exact native download. The managed Hub descriptor and real shared editing evidence remain open. [R237 evidence](ifc-r237-release.md) · [Production gates](ifc-production-gates.md).
