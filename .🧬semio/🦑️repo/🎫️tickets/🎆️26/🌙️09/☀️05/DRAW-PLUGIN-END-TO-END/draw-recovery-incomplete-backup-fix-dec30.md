# Recovery backup completeness warning — 2026-12-30

The library recovery download now returns whether all stored image blobs were included. The recovery panel displays a localized polite live status if a saved backup omits images and a separate localized status if saving fails. Complete backups do not show the warning. A newer download or an unmounted panel invalidates earlier asynchronous results; the partial backup remains downloadable.

A mounted regression drives the real recovery panel, libraryRecoveryV1, storedDocumentFileV1, and memory-backed document store with a missing or available referenced image, in English and German. It verifies the archive is captured in both cases and uses a language-neutral fixture with SQLite as an independent warning oracle. The missing-image cases failed before the change, while complete controls passed: run 20261230T191043826Z-22303-lzmeiy. The full recovery suite passed 28/28 after the change, including stale download results and save failure: run 20261230T191209681Z-430-c7x0gv. This is mounted DOM and memory-store evidence, not a native download or release candidate test.

Production: ShellHost/🛟️browser-recovery/📚️library/🟦️.ts, ShellHost/🛟️browser-recovery/🟦️.ts and 🟦️.tsx. Tests and fixture: ShellHost/🛟️browser-recovery/🧪️tests/🟦️.test.tsx and incomplete-backups.json.
