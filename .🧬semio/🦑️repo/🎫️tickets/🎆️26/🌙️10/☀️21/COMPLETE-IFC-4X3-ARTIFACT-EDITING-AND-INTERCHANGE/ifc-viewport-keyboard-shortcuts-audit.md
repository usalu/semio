# R137 viewport modified keyboard input audit

Read-only execution of the actual viewport-input.ts keyboard handler with a fake canvas; Node stripped TypeScript and substituted only the unrelated zoom clamp import. Receipt 20261228T161307283Z-67145-rc23ql. No browser or platform shortcut dispatch was run.

With canvas focus, synthetic Ctrl+= and Meta+- each called preventDefault, changed camera zoom and redrew. Alt+ArrowLeft and isComposing+ArrowRight each called preventDefault, changed camera yaw and redrew. Plain ArrowLeft correctly orbited, and Shift+ArrowLeft correctly panned, each preventing its default.

The source is viewport-input.ts:66–75: its handler uses key and shiftKey, without checking ctrlKey, metaKey, altKey or isComposing, then prevents the event for recognized keys. The canvas is keyboard-focusable in index.html:170. Thus page zoom, browser navigation and IME behavior may be intercepted when the browser delivers the corresponding event; actual reserved-shortcut delivery differs between browsers and operating systems. A guard for those four flags before dispatch is a narrow correction while retaining Shift-pan, with cross-platform browser validation and schema-first positive/negative controls as follow-up.

Exact audited viewport-input.ts SHA-256 `2a8836424ca7bf335edb9d6652b755d7735281db5e4861939cdfa113e0a50d5f`. The audit itself was read-only.

## Source correction

The schema-first regression dispatched cancelable keyboard events through actual `connectViewportInput` using JSDOM. The existing source failed six shortcut, composition and already-handled cases (`20261228T161350229Z-68408-tgzpko`). A single handler guard leaves Alt, Control, Command, composition and already-handled events untouched. It retains Shift with arrows for panning and Shift with plus for zoom, along with ordinary orbit and Fit. The shadow passed all 12 tests and 34 assertions, guarded postimage `ad9587722c77290f5aec113155c4f78c656d9062a92a5bfac1d511ff9737fb2b` (`20261228T161409950Z-69158-xcnjvz`).

The exact file was claimed `20261228T161427759Z-69543-pt77yq`, updated atomically against the audited preimage `20261228T161438450Z-69791-5c4zdc`, and independently passed the same JSDOM acceptance on ordinary source `20261228T161446196Z-69986-2h1jmq` plus diff whitespace `20261228T161446200Z-69987-rvwx7h`. The claim was released `20261228T161452045Z-70075-4n4lfj`. The current installed Pages build remains R137. The combined import candidate will include this verified source change and still needs exact browser and build acceptance.
