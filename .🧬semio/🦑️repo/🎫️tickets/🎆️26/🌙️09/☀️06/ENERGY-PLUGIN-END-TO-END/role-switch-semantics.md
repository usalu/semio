# Role switch semantics

The existing app-navbar test renders a synthetic role switch and does not cover the authored scope hook. The fixture in `ShellHost/🔎️command-bar/🔶️scope/🧪️tests/🔣️.json` now drives EN/DE cases of the real `useScopeState` role switch. Testing Library role/name queries independently check desktop visible labels, compact mobile icon-only names, group name, selected state, active viewer read-only description/title, and inactive mobile tooltip. This verifies live source rather than the pinned prototype.

The focused suite passed 10/10 under single-worker jsdom via `repo tools exec --light vitest` (run 20261226T211312567Z-45540-zg9tgl). The repository test-file request was canceled after waiting for admission. No production source or Pages files were changed; the pinned prototype's axe result is not claimed fixed.
