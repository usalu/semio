# Remodel Tasks access

Removed only `os.openTaskManager` and `os.task-manager` from Remodel’s product-hidden list. The existing OS palette command and canonical bottom-right panel now pass the product offer filter; Hub, chat and settings exclusions remain in the policy. No new task or panel route was introduced.

A neutral fixture, Ajv schema check and focused DOM tests passed 5/5 after the offer test first failed. They check the registered OS palette command, filtered canonical panel tab, focusable labeled mobile panel button, and a real spawned-job ledger row whose cancel button invokes the owner once in both English and German. The check is jsdom/component-level: it does not prove full desktop/mobile shell navigation, an actual worker cancellation, measured Scale units or a fresh browser/native artifact. This live edit postdates the held b3 source cut and needs a new authorized cut before release.
