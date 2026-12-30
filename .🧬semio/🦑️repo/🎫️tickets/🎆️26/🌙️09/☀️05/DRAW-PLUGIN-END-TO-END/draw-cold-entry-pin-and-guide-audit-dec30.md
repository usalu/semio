# Draw verifies executable bytes on cold launch and reload

The Pages browser smoke check pinned the exact startup manifest on normal navigation and the module bytes after an upgrade. It now also checks the executable entry returned to the browser on both cold launch and reload. Both response observers are installed before navigation, and the same verified manifest supplies the entry digest and expected byte length. Same-length altered bytes, wrong URLs, redirects and failed HTTP responses fail acceptance.

The independent Node checks use a controlled browser-response port to exercise both navigation phases and compare neutral manifest vectors against a separate SHA-256 implementation. Two independent Sharp PNG cases for a potential persisted-guide overlay also passed. All eight checks passed in `20261230T045146550Z-33817-kbdyyw`, and the Playwright harness syntax passed in `20261230T045147387Z-32520-1mfydt`. A browser proof of real response observation still requires the pending production run.

The active Draw model has no persisted guide collection. The existing guide command and inspector fragments are disconnected from the active model and have no registered UI route. The exploratory image check remains a ticket input and is excluded from active release checks. Its passing sample does not establish that the current product can create, edit or persist guides. See [the corrected source audit](draw-persisted-guide-gap-dec30.md).

The two currently free fleet hosts could not take Draw's managed work. The readiness role on one is explicitly disabled, and the other's readiness record is stale. Local release producers remain in the memory queue.
