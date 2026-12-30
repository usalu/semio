# Root worker browser smoke

`root-worker-browser-smoke.ts` is an isolated Chromium gate using the ticket's `servePagesStatic` on an ephemeral loopback origin. Its disposable site, worker fixture and `result.json` are under the chosen fresh ticket-generated run directory. It does not touch the actual Pages candidate, register against its origin, or change product source. Dry-run validates its arguments and plan without launching a browser.

The fixture serves one stable root entry importing a versioned module. It observes the actual `navigator.serviceWorker.register` result, root scope, active worker, page controller and exactly one registration; the server does not supply a scope override header. The worker fixture separately simulates `/_semio/plugin-modules/smoke` and a digest-verified cached static response. It changes the root entry to a second emitted worker, requests an update, waits for the page to observe the new controller, and opens another controlled client. Old and new clients retain separate pins in the fixture's own IndexedDB, each resolves its expected cached generation offline, the simulated broker route responds, unrelated document traffic fails offline, and there remains one registration. The fixture uses `skipWaiting` solely to exercise the update; it is not evidence that production activation is safe.

Run only through the normal capacity broker, for example:

```
repo capacity run --memory=700 -- repo tools exec --light bun -- <ticket>/root-worker-browser-smoke.ts --run <fresh-name>
```

The admission queue may remain waiting behind active builds. The fixture producer `root-worker-fixture.mjs` has two independent Node tests: both generated workers parse as JavaScript modules, and Python hashlib independently confirms their pinned digests. The five root-entry/schema/path tests and the small static-server MIME/root-path test are documented in ROOT-WORKER-CONTRACT-DRAFT.md. These do not replace Chromium execution.

The broker endpoint, release pin store and cached payload here are deliberately small simulations: this gate does not run the real typed module broker, the proposed persistent owner, actual product scripts, Pages deployment headers, the real release manifest, offline navigation or document IndexedDB. It does not test service-worker process termination, crash recovery, concurrency beyond two controlled clients, browsers other than Chromium or accessibility. Those remain integration gates. The fixture's pin store has a dedicated test-only database; it never opens or changes application documents.

The `root-worker-r1` browser request is queued through the capacity broker (command session 63603); at the last observation the memory warden held new work while the host recovered. There is no browser pass or failure yet. The gate is left queued without bypassing admission. Fixture syntax and independent Python digest checks passed.

Chromium `root-worker-r2` was admitted and passed after the fixture's Playwright response-header API was corrected. `🗑️generated/root-worker-r2/result.json` records actual root scope and controller, exactly one registration before and after the fixture update, distinct old/new clients with their own offline verified asset, and the simulated broker route. The earlier r1 failure was in the test harness after initial root activation. This remains a fixture result, not a real broker or deployed Pages result.
