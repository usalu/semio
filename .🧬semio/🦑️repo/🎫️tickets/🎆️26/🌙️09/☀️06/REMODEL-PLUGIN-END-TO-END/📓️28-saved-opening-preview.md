# Saved document opening preview

The browser document opening cover may show an existing PNG thumbnail only when it belongs to the exact archive being opened. BrowserStore hashes the already-read archive and, in one read transaction, compares its digest and byte length to the current saved head and verifies the stored thumbnail generation against that head. Recovered checkpoints do not request a preview. This does not create or infer thumbnail content.

The cover subscribes before the first lookup. Relevant changes clear the image and fence outstanding asynchronous lookups; cancellation and retirement unsubscribe, revoke the object URL, and prevent late replies from restoring the image. Invalid PNG signatures and image load failures are ignored. The normal progress and cancel controls remain available.

Production changes are in `🏪️store/🌐️browser-store/🟦️.ts`, `📚️DocumentLibrary/🚪️starting-cover/🟦️.ts`, and `📚️DocumentLibrary/🪝️shell/🟦️.tsx` under `🧰️framework/🛍️products/💻️os/🔨️modules`.

The new tests were run red before implementation and then green. The BrowserStore suite passed 18 tests and 199 assertions, including the independent Node digest and Ajv schema oracles. The starting-cover suite passed 10 tests, including stale asynchronous replies, relevant changes, cancellation and URL retirement. The actual DocumentLibrary shell startup suite passed 4 tests, including current-head and corrupted-checkpoint recovery cases; its neutral two-pixel PNG was generated and decoded independently with pngjs. Both component suites used ticket-local Vitest configurations with jsdom; no full product browser or release candidate was run.

This only displays an already available, head-authorized thumbnail. The current Remodel product has no outbound 2D picture for the existing saved-thumbnail producer, so this change does not by itself establish saved gallery previews for Remodel. Real native rendering and end-to-end thumbnail production remain separate work.
