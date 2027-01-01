# Mounted Plan outline acceptance

The required `gaps-views` scenario now includes `plan-outline-keyboard` in English and German. The existing runner creates the real reference house, exports native JSON and uses its wall and opening IDs to identify actual listbox options. It opens the localized Plan control, navigates with Home and ArrowDown, exercises Enter replacement and Space toggle, checks the guest-published `aria-selected` state and verifies focus returns to the drawing. When the real model has more than one page it checks PageDown/PageUp and selection retention. The reference house may fit on one page, so this condition is not a guaranteed paging proof.

The suite identity at capture is `35a130b6a4180a42ef20f2c8224172706342290076c32edb95a5671b7709c029` across 87 files, recalculated after these changes. The test closure contains `bim-plan-outline-acceptance.ts` and its neutral vectors; a new capture must be bound to the exact later candidate and reverified, particularly if another worker edits the suite.

Governed Bun run `20261231T162345295Z-77967-4ghnp6` passed 12 tests / 31 assertions, including the independent SQLite target oracle and exact EN/DE gap collection in the captured suite. Bun loaded the TypeScript modules. Browser execution was intentionally not started under the memory gate; actual mounted behavior, timings, labels and cursor paging remain unverified.
