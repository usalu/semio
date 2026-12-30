# Shell application and mobile tab repair

The strict TypeScript check of the actual ShellHost entry completed with exit 0
at 08:23 UTC using Node with a 2,100 MiB heap. Earlier failures included
document replacement's missing result type, per-window fault state shape,
archive call ownership and locale propagation. This check is against the live
source tree at that time. The governed release cut has its own source receipt.

- Window search now restricts cross-window tools to the focused mode. Each
  rendered selection carries both the committed search owner and the exact
  destination program and window. A retained callback is refused after a mode
  switch, a return to the same mode, or unmount. Tool definition IDs deduplicate
  repeated translated rows. Real register reads at focus loss also keep primary
  and spawned tool and utility state isolated.
- Restored per-window spawned faults from the reducer's keyed map. Shell state
  carries the New Document operation's Boolean result and cancellation signal.
  Attached and detached readback requests check the exact live owner and
  cancellation. Folder reconnect progress uses the folder reopening state
  consistently. Terrain HUD receives the same locale as its child controls.
- The mobile tab frame now reserves 44 CSS pixels for each arrow, and tabs and
  arrow controls meet the same minimum. This reservation limits page step and
  preserves keyboard target visibility and focus when an arrow disappears.
- Browser document picture routing has eight neutral attachment cases. The
  Canvas type-ahead fixture adds eight representative keys to the already
  shared controls corpus so another pane retains its input focus.

## Reproducible checks

- Mode-window render plus window search used existing fixture data and 26
  tests. Initial run found 7 failures. A separate SQLite query checked the two
  mode selections and five callback lifetime transitions.
- Browser Library owner suite passed 3 tests and 61 assertions, with SQLite
  checking route ownership and attachment uniqueness.
- Canvas type-ahead passed 14 jsdom tests. The mobile Layout journey used real
  Chromium and actual compiled Tailwind styles in both EN and DE at 320, 375 and
  430 px. The run covered keyboard selection, resize, exact seams, arrow touch
  and key activation, and reduced motion. All five tests passed with the
  workspace's PanelTabBar overflow suite. Its red run observed 24 px touch
  controls and a scroll step of 252 px against a maximum of 232 px at 320 px.
- Current raw test logs use generated labels `mode-windows-green-0820`,
  `spawned-library-attachment-0820`, `type-ahead-0820`,
  `mobile-overflow-green-0822` and `shell-root-strict-0824`.
