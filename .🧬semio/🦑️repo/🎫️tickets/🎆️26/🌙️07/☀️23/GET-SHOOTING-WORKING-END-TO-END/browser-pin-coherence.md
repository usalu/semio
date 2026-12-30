# Browser shell pin coherence

The frozen Shooting source predates the live library deletion protection. The prospective b4 overlay already pins the live shell, library schema, browser store and browser library. The additional coherent source pins are:

- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📚️DocumentLibrary/🟦️.tsx`.
- `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🌐️browser-store/🤝️handover/🟦️.ts`.
- `🧰️framework/🔨️modules/🖱️ui/🧱️elements/🪢️SharedBorderRow/🟦️.tsx`, where the UI package resolves this source: the live library passes an object-valued `scrollable` that the frozen prop type and frame layout do not support.

The live shell passes `ready.tab.protect` and `subscribePresence`; the live library uses both, imports `documentsHeldElsewhereV1` and `BrowserProtectionV1` from live handover, and selects `failedLockUnavailable` from the already-pinned library schema. The old frozen component ignores those props and calls remove/purge without the cross-tab lock, so another tab can delete the document of a live writer. Live handover adds the protective lock and makes forced takeover respect it. The listed pins form the smallest examined coherent group for that behavior; existing type and browser checks should verify the actual UI package resolution and dependencies.

Frozen `browser-store/📚️library/🟦️.ts` also lacks `copyVersion`, although the frozen shell calls it when opening a previously proven version as a new document. The already-planned live library pin supplies it; the live store pin supplies its related transactional reference and purge safeguards. This mismatch affects that recovery option, not the normal worker rebind or initial two-tab writer claim. Source review alone does not establish a packaged browser pass; the coordinator owns validation.
