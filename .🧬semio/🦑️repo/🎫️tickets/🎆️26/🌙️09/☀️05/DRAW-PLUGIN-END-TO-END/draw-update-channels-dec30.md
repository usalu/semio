# Draw update preparation and library focus

An update left a sibling tab’s timeout and reply channel open after another tab refused to save. A retry could therefore overlap resources from failed attempts. A throw while posting to a disappeared tab also left the timeout behind. The Node MessageChannel regression first failed with one surviving deadline after a refusal.

One deadline now bounds the entire set of tab save requests. All sender ports and the deadline are closed on success or failure. A false reply, a posting failure, and a timeout still prevent activation. A subsequent attempt can activate only after every tab replies successfully. The neutral fixture covers refusal with a stalled sibling, posting failure with a stalled sibling, timeout, and a successful retry.

The boot and offline suites passed 57 tests. The controlled Vite release staged, was independently verified, and promoted to a temporary directory with receipt and installed-byte verification. The isolated Vite source witness also passed for ten authored Draw inputs after the library focus change.

The [library focus report](library-delayed-focus-dec30.md) records 37 passing mounted tests. The [WebKit evidence review](webkit-interop-evidence-dec30.md) identifies the next diagnostic run. A real WebKit outcome remains open because the retained error record omits the failing module URL and test phase. The official build jobs were still live in host memory admission. A fresh production release has yet to reach the Pages checkout.

The [two-tab probe review](draw-two-tab-probe-review-dec30.md) verified release identity and handover ordering through three controlled navigations. The positive browser run is pending.
