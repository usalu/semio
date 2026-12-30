# IFC editor R233 release evidence

R233 is staged and byte-verified in the local Pages checkout. The eight payloads total 6,547,801 bytes and have inventory `78a116b5796956ef9af4a3348e4bba28605d72ed0262a31af017d7acc6f17c72`. The user retains commit and push. The runnable proof was staged December 27 at 04:26 Europe/Berlin.

The native IFC2x3 inspector presents exact parsed quantities as readable decimals, for example 250 mm and 25.749999999991743 m². The display preserves negative zero and uses scientific form for extreme values. Decimal.js independently checked the closed vectors and 500 additional values. Chromium verified read-only display, localized SI units and byte-exact native downloads. [Exact display evidence](ifc-quantity-display-candidate.md)

An actual Enter key on Cancel during an IFC load previously left focus on the document body when Cancel became disabled. Operation completion now restores the initiating control when Cancel still has focus. A user-arranged focus move stays in place. Chromium verified both behaviors, continued inspection of the previous model and its exact native download.

| Verification | Runs |
| --- | --- |
| Exact R232 keyboard reproduction and focused virtual fix | `20261229T192015362Z-70993-qk064g`, `20261229T192117863Z-78594-gictqk` |
| R233 composed TypeScript and independent package authentication | `20261229T192204391Z-84619-7xz38n`, `20261229T192222363Z-87253-8g0vv7` |
| R233 exact focused Chromium, 7 tests and 127 assertions | `20261229T192227752Z-88162-m2k2rl` |
| Decimal and unit owner tests, 14 tests and 570 assertions | `20261229T192256661Z-93256-90cqf2` |
| Guarded source install, ordinary build and ordinary TypeScript | `20261229T192246268Z-91389-wsiuac`, `20261229T192256652Z-93255-n3qmbj`, `20261229T192256665Z-93254-5hjd1h` |
| Stock Firefox 162.0.1, official exact quantity decimals and native download | `20261229T192327674Z-97967-ozfaia` |
| Ordinary byte match, stage, installed byte match | `20261229T192302800Z-94268-gdbq72`, `20261229T192307233Z-95057-2ah0a4`, `20261229T192310899Z-95753-x9sgas` |

Complete exact Chromium passed 152 tests and 1,544 assertions across 121 files in `20261229T192246268Z-91388-afoqpa`. Independent receipt verification `20261229T192610826Z-3305-2fpyqb` confirmed case inventory `7154897b5fcd0405764bc07a54414a2929af17fbf39d98875466a0a16892d189`. Native ACK and authenticated shared Hub release gates remain open. [Production gates](ifc-production-gates.md)
