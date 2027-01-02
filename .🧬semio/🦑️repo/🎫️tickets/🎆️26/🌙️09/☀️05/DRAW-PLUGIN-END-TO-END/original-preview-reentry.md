# Sharp original preview recovery on viewport re-entry

A transient original read or decode failure is intentionally suppressed while that original remains visible, preventing a retry loop. Previously its failed key persisted when every instance left the viewport, so panning back to an unchanged scene never attempted another sharp preview unless a separate scene sync occurred.

The Canvas2D session now removes a failed key once no instance of that original is in view. Re-entering view triggers the existing bounded read path. A second visible layer using the same original keeps the failed key suppressed, and a continuously visible failure still does not loop. This does not add a timed retry while the original stays on screen.

A neutral fixture drives the actual session through initial failure, another visible layer sharing the key, an empty viewport and re-entry. The new test was red before the change (`20270101T144814782Z-46152-5cdljp`) and the full original-cap suite passed 20 tests afterward (`20270101T145002574Z-80268-0a4wv7`). Chrome Canvas independently confirmed the four fixture viewport states (`20270101T145002574Z-80269-xmh4wj`); it did not exercise the mocked original port. Scoped `repo limits` reported no findings. No signed editor or remote outage test is claimed.
