# Draw offline preparation after reconnecting

The launcher now tells its controlling worker when an offline-preparation request comes from a restored connection. If a refill is still running, the worker remembers that signal. A transient failure in the active refill then gets one follow-up attempt. Concurrent online messages still share the active task, and a successful fill does not repeat. A stale release still follows its existing update path. Previously, a request to resume could attach to the transfer that was about to fail and disappear with it.

The neutral fixture covers a delayed network failure, recoverable HTTP 503, duplicate reconnect notices, a successful transfer, and a stale HTTP 404. The launcher test exercises the actual online event. The staged-worker integration uses real loopback HTTP; after reconnect and the first 503, exactly one retry fetched the missing asset, the retained cache entry was not fetched again, and the worker reported readiness only once all verified inventory entries were available.

The combined launcher and offline suites passed 121 tests across 23 files. Controlled Vite staging and digest-pinned promotion verified the fixture’s installed bytes. These runs do not establish offline behavior of a fresh production build in a browser.
