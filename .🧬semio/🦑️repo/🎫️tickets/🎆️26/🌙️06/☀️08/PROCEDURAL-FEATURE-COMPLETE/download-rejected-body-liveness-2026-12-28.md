# Rejected download body liveness

The site downloader awaited cancellation of rejected HTTP response bodies before it could retry or report an error. Node standard Web Streams allow an underlying cancel promise to remain pending. A real downloader test with a 503 followed by a valid exact response timed out before the change (20261228T154558810Z-3009-5v3oyj). The default Vitest discovery also found the cached mirror, so both duplicate discoveries failed with the same assertion; the subsequent run explicitly excludes .cache.

The three rejected response paths now initiate cancellation without waiting and consume any cancellation rejection: unsuccessful status, changed resumed ETag and unusable 206. Their existing retry, identity refusal and full fallback conditions are unchanged. The language-neutral rejected-body.json fixture drives Node node:stream/web against the actual downloadFiles owner. It checks a successful 503 retry, fatal 404 and unsolicited 206, resumed changed identity refusal, and invalid range fallback to the exact original bytes. Each verifies cancellation was invoked while its promise remains unresolved.

The focused existing download owner suite passed seven tests in four files (20261228T154702895Z-5645-mvrhng):

```sh
repo tools exec --light vitest -- run "🏢️semio-tech/🎡️play/🔨️modules/🌀️procedural-site/⬇️download/🧪️tests" --environment node --exclude "**/.cache/**"
```

No browser or product build was run. The independent stream oracle is Node native Web Streams, not a browser network stack.
