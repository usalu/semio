# Store refusal memo audit

The live offload owner `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚀️offload/🟦️.ts:188` returns the existing full-store memo without rewriting it. The policy's `storeFullMemoMilliseconds` is 30,000. `🚀️offload/🚦️admission/🟦️.ts:41` admits a memo only when its timestamp is not in the future and its age is strictly below that window.

The sole live-source call to `rememberFleetStoreRefusalV1` is the HTTP content client's `onWriteRefused` callback at `🚀️offload/🟦️.ts:211`; `🗄️content/🟦️.ts:151,216,218,228` invokes it for a 507 response to a content or action-cache PUT. The callback writes a fresh timestamp keyed by endpoint and namespace. Propagating the memo itself through the normal decline path does not call that callback. Concurrent in-flight writes can independently observe a new 507 and refresh the shared memo.

At the observation, `.cache/b/r/m/u/offload-store-full.json` contained timestamp 2026-12-21 05:09:15.147 UTC, about 26 seconds old; the memo was rewritten after the previously observed 04:59 and 05:04 refusals. The receipt alone does not identify that writer or prove the running cut has exactly the live implementation. Repeated memo outcomes across several minutes therefore do not by themselves prove indefinite memo renewal or a stale TTL. The 507 detail does not establish the underlying capacity cause.

No production change is justified by this evidence. A focused future regression can inject a clock and content port to show that reading or propagating a memo never changes its timestamp, that it expires at 30 seconds, and that only a separate actual PUT 507 starts another window; a request-specific write receipt would distinguish concurrent fresh refusals from stale propagation if the issue recurs.

The current memo hash matches the current local fleet facts' instance and resolved cache endpoint host and port `192.168.178.70:6094`. The same facts declare `g1-server` as both cache publisher origin and execution origin; they do not prove that the two services share a process or volume. This comparison read local facts and memos only and did not reveal credentials or make a network request.
