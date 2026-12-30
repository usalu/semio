# Inactivity during Draw release downloads

Verified release transfers now time out after 30 seconds without network activity. Successful headers and nonempty body chunks renew the deadline. The deadline covers a stalled response or body read and does not limit the total duration of a steadily progressing download. It aborts that request and clears its timer. Bytes still require the release length and SHA-256 before they enter the content cache. A timeout remains a recoverable transfer failure, and the worker can retry after a reconnect.

- Two real loopback transport fixtures failed before the change because no deadline was scheduled (`20261230T040612987Z-59700-fo8773`). The current tests deliberately fire the deadline before headers and after a body chunk, observe the actual connection close, verify no partial cache write, and retry successfully. Full startup and worker suites passed 159/159 in `20261230T040815740Z-25994-fv3tcx`.
- Controlled staging, pinned promotion, installed-byte verification and simulation of the packaged worker passed in `20261230T040735772Z-4969-lrhklg`.
- Repeated Take over activation now shares one request and waits for editor reopen before re-enabling the control. The mounted save-state suite passed 16/16. A separate document-switch fence is still in progress. [Takeover verification](draw-takeover-single-flight-dec30.md)
- Draw clears the remembered vertical caret column after native modified navigation. The mounted overlay suite passed 22/22 using simulated native caret placement. [Keyboard navigation verification](draw-text-modified-navigation-dec30.md)
- The promotion inspector now checks canonical destination and journal paths against the native 256 UTF-16-unit limit. The neutral boundary cases and native check agree. [Installation path verification](draw-install-path-budget-audit-dec30.md)

The fresh production and Chromium runs remain live in host admission. The controlled promotion fixture did not replace the installed Pages preview.
