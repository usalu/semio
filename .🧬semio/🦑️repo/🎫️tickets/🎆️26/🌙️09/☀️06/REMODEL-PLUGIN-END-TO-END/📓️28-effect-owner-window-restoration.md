# Window effect owner type restoration

The held d750 `ShellEffectOwnerForward` explicitly declares `windowCurrent?: () => boolean`; live sharing had lost that field while the actual `isCurrentEffectOwner` callback still invokes it before the browser actor and plugin/session/origin checks. Restored that exact declaration in `ShellHost/🧩️shell-core-state/🟦️.ts`; no owner check or capture semantics changed.

The language-neutral fixture `🧫️effect-owner-window.json` drives the actual extracted current-owner callback with mocked host state: live, retired window, retired actor, changed plugin, stale origin, and optional absent window. After the expected initial missing-field failure, 2 tests / 8 assertions pass with AJV fixture validation. The focused strict TypeScript check of both trace consumers, previously failing on TS2339, now passes. Mounted behavior and full strict are owned separately by the canonical worker.
