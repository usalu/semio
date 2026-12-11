# 🛡️ Front

The repo MCP front is the process a client's stdio session talks to. It is small, depends on nothing but the standard library, and never links the repo build: every byte it does not need is forwarded verbatim. The backend (`repo mcp`, `repo dev mcp stdio os …`) is a child that may be replaced at any time.

## 🧭️ Behaviour

1. **Instant start.** `initialize`, `ping` and `semio/front/health` are answered by the front itself. `tools/list` is answered from the snapshot of the last healthy backend (`<installation>/front/<name>.json`) until the backend is ready; when the live list differs the front sends `notifications/tools/list_changed`.
2. **Lazy binding.** The backend starts in the background at once; the handshake is replayed into every new backend (`initialize`, `notifications/initialized`) with the parameters the client sent.
3. **Reconnect.** When the backend exits the front starts a new one (backoff 0.25 s to 5 s, forever). Reads (`*/list`, `resources/read`, `prompts/get`, `ping`) that were in flight are replayed; a call in flight gets the typed fault `backend-lost` (it may have taken effect). When `<installation>/current.json` or `dispatch-native.json` changes (a new generation was installed) the front replaces an idle backend with one of the new generation; a busy backend finishes its calls first.
4. **Bounded wait.** Requests that arrive while no backend is ready wait up to `SEMIO_MCP_FRONT_WAIT_SECONDS` (default 120 s), with `notifications/progress` every 2 s when the client sent a `progressToken`. Then they fail with `backend-wait-expired`, or with `backend-unavailable` carrying the backend's own last words when it cannot start. Faults carry `data.kind`, `retryable`, `en`, `de` and a remedy; no language is the default.
5. **Probe.** `repo mcp --front-health` (or any front-served invocation with that option) starts one backend, completes the handshake and lists the tools; prints one JSON line on stdout and the result in English and German on stderr; exit 0 healthy, 3 not.

## 🚪️ Where it runs

The stable installed `repo` (the dispatcher that selects the generation) serves `mcp` and `dev mcp stdio os …` through the front instead of handing the process over, and resolves the generation again for every backend life. Direct builds and the backend child itself (`SEMIO_MCP_FRONT=1`) never front.

## 🧪️ Tests

`🔁️session-across-restart` drives a fake client through boot delay, crash, generation change, refusal, snapshot and early end of input against a scriptable fake backend; `🔬️scan-against-serde-json` checks the top-level scanner against serde_json (the third-party reference) on the shared vectors in `🧫️fixtures`.
