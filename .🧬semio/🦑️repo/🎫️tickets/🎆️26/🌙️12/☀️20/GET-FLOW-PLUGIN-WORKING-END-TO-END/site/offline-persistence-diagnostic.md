# Receipt-bound offline persistence diagnostic

`offline-persistence-diagnostic.ts` is an opt-in ticket diagnostic, separate from the required candidate gate. It imports the existing `Flow` interactions, candidate descriptor admission, site receipt verification and browser error watchers. It does not modify product source, the required promotion gate or any existing case ID.

For each of English and German it opens the candidate root in a fresh browser context, creates an empty Flow document, inserts and evaluates the existing `primitive.number` fixture, waits for the browser save state, and records the browser-local document/actor identity and node ID. It calls Playwright `context.setOffline(true)` and verifies `navigator.onLine` is false before changing the node through the same public control to 37. It checks the evaluated output and saved state, closes the original page, and starts a new page in the **same context** while still offline. If the page loads, it must have the same document, actor, node and evaluated value with no page or same-origin request failures. It then reconnects, starts another new page, and separately checks the same identities and value. The offline edit is not called durable merely because a saved marker appears: a later page must recover the edited value.

The outcomes are separate: `offlineEdit`, `coldOffline`, `onlineReload`. Only an explicit `net::ERR_INTERNET_DISCONNECTED` from the cold navigation itself is `unavailable`; a timeout, other network error, bad response, page/asset error or failed restored-value check is `failed`. A cold-navigation disconnection plus successful reconnect is `partial`, not a claim that offline support is absent or a promotion pass. The restored-online check still runs after a failed or unavailable cold page. A changed receipt, missing language or failed edit/reconnect makes the overall verdict `failed`; all three checks in both languages and unchanged receipt are required for `passed`. Exit status is 0 for passed, 2 for partial and 1 for failed. A report at `🗑️generated/acceptance/offline-<release>-*/offline-persistence.json` records the release, receipt SHA-256, component descriptors, observations and limitations; no accepted-candidate receipt is written.

This is a new page in the same profile/context, not a complete browser-process restart. It does not claim cold offline support when navigation could not be loaded, cross-device collaboration, a different origin, or an offline save under longer disconnection. Same-origin request failures during the editing interval are retained as evidence; offline cold-page and reconnected-page failures are separately checked. Existing browser operation and timeouts may still reveal real candidate gaps; no candidate result is asserted yet.

After the active component build and full candidate gate are settled, run:

```text
repo tools exec --light bun -- <ticket>/offline-persistence-diagnostic.ts <receipt-pinned-candidate-folder> chrome
```

Run sequentially with the full gate on the busy host. The fixture uses disposable contexts and a receipt-verified ephemeral local origin; it never touches the user's profile. The main gate remains responsible for promotion.

## Test evidence and limits

- Red runs `20261229T182243996Z-31843-0ngp28` and `20261229T182403566Z-35097-9q207a` showed the missing verdict and driver respectively.
- `20261229T182540140Z-38874-qdyvq9`: two passing tests, 47 assertions. Ajv validates the language-neutral `offline-persistence.json` against its schema; SQLite independently checks bilingual verdict and explicit-disconnection classification. A real driver-port test verifies that reconnect remains independent of the cold-page failure and that failed edits cannot yield a restore claim.
- `20261229T182540136Z-38875-mcnvud`: no-argument invocation reached its intended usage error after resolving imports. This is not a browser run. The actual Flow selectors, save markers, offline page loading and recovery have not been tested against a published candidate; no compiler or candidate browser was started.

## Ticket file hashes

- `offline-persistence-diagnostic.ts`: `6f9e889c3001c5a43c0470f76eafe7cbf1b15a58c2f3132c073372d00e8603ec`
- `site/offline-persistence-verdict.ts`: `4f6dbba0512e430b38c0b40c8b8257755b115eeb6ee45e9945f2a5b3a8521505`
- `site/offline-persistence.test.ts`: `5ba6c1790d26e332d2ea5514e58db4a6a62b925d877088189acc172b7ac5df12`
- `site/offline-persistence.json`: `e63c21f03375e8c8a8993ec1c73ad442eb5a9ddfcb51604ee69b51da56d99bb8`
- `site/offline-persistence.schema.json`: `45f922d6d3d93fc5e4ae1fada46562de3c24bbcb1448ea2a0213192875516eb2`
