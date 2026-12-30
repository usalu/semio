# R310 unset property inspection timeout audit

The full R310 managed batch `20261230T041857591Z-46930-88fgmj` timed out after clicking Inspect Properties: `#property-selector` was hidden, disabled and empty. The six-variant test took 58.1 s in that batch; its log does not capture status, active operation, selected entity or page errors, so it does not determine why inspection did not publish.

On the exact `🗑️generated/r310-ordinary` package, the unmodified targeted suite passed 3 tests / 42 assertions in `20261230T042452394Z-65648-l82m5c`. The separate `ifc-unset-timing-audit.test.ts` then repeated opening, selecting #16, inspecting and selecting #17 across 36 fresh pages, both languages and the private/shared/unit inputs; all passed `20261230T042557819Z-68584-hwfh2l`. The diagnostic records selected entity, control state, status, dialog and page errors if that path fails.

This evidence does not establish a product regression or rule out a rare one. The long batch duration suggests a timing or resource contribution, but the log is insufficient to identify it. No source fix is justified without a repeatable failing state. Ordinary and registered sources were not changed.
