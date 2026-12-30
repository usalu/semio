# IFC editor R235 release evidence

R235 is staged and byte-verified in the local Pages checkout. The eight payloads total 6,550,467 bytes with inventory `ec328d2d220286079083c87448291209b23cf223877e2a691e4f502d7efd8ad8`. The user retains commit and push. The runnable proof met the December 27 milestone at 04:26 Europe/Berlin.

On exact R234, Ctrl+Z while the replacement confirmation held focus still invoked the document Undo action. Keeping the original model then exported its reverted wall Name. R235 keeps document history shortcuts inactive while any modal is open. The browser verified that keeping the model exports the previously accepted bytes, that Undo and Redo remain in the right state, and that Ctrl+Z again restores the exact original bytes after the dialog closes.

| Verification | Runs |
| --- | --- |
| Exact R234 native keyboard reproduction | `20261229T194437719Z-38416-17sei2` |
| Composed strict TypeScript and independent package authentication | `20261229T194502576Z-39027-w23dk7`, `20261229T194514386Z-39405-9mqhwj` |
| Exact focused Chromium, 5 tests and 27 assertions | `20261229T194520396Z-39590-ftvlg8` |
| Guarded source install, ordinary build and ordinary TypeScript | `20261229T194545743Z-40238-oosd5c`, `20261229T194553787Z-40518-f710bh`, `20261229T194553769Z-40517-o55h0k` |
| Stock Firefox 162.0.1, trusted native Ctrl+Z and exact IFC downloads | `20261229T194713814Z-43207-s5lnm9` |
| Ordinary byte match, stage, installed byte match | `20261229T194603479Z-40820-mviidx`, `20261229T194607680Z-40928-srk8co`, `20261229T194611535Z-41040-y63760` |

The first exact Chromium sweep `20261229T194545754Z-40237-zx2egh` completed all eight slices with a single 90-second wait timeout in the large same-view section case before section interaction. The same pinned package passed that case in 1.095 seconds in isolated `20261229T194951371Z-48750-mfucm8`. The full exact repeat `20261229T195130826Z-51661-ihbm5s` passed that case in 0.955 seconds. Its one failure was a different 30-second wait for the editor to become visible after choosing English. The same pinned package passed the complete affected slice, including that case, in `20261229T195657485Z-62867-a6mz6u` (16 tests, 124 assertions). The causes remain unverified. R234 completed 157 tests and 1,588 assertions across 124 files and verified native IFC edits in Chromium, Firefox and WebKit. Managed ACK passed. Authoritative Hub descriptor and shared-edit verification remain open. [R234 evidence](ifc-r234-release.md) · [Production gates](ifc-production-gates.md)
