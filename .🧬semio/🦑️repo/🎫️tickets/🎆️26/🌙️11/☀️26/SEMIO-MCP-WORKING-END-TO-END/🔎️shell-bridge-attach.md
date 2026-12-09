# 🔎️ Attaching a Semio Shell to the MCP Bridge (2026-12-08)

**Short answer:** Start the React shell dev server (`playground:s`) in a normal browser tab. It serves an offer endpoint on localhost, and the page dials the gateway's bridge by itself once it is open. I did not run anything. Note that the documented start command goes through `repo dashboard`, which you asked me not to run; the command is reported below only as documented.

**(1) Start command and URL**

- Documented shell start, once after cloning: `repo dashboard run workspace:setup`. Then `repo dashboard run playground:s --param renderer=react --detach --wait-ready`, which prints `http://127.0.0.1:6070/`. Source: `/Users/ueli/Documents/semio/README.md:138-142`.
- Other ports: wgpu renderer 6066; two-user pair with `user-slot=1` and `2` at 6072 and 6073 (`README.md:704-707`).
- The MCP side is `semio run tool:workspace/os-mcp-http --detach --wait-ready`, which serves HTTP MCP on 8792 (`/Users/ueli/Documents/semio/🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/README.md:43-45`). That is a separate HTTP gateway, not the shell. The root `/Users/ueli/Documents/semio/📋️project.json` declares it as `os-mcp-http` (lines 1002-1018), and the compound `s-with-os-mcp` (around line 1558) starts it together with `playground:s`.
- The shell's own dev server comes from the Vite builder `/Users/ueli/Documents/semio/🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🏗️builder/🌐️vite/🟦️.ts`. The dashboard-facing entry is `/Users/ueli/Documents/semio/🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/📦️packages/🟦️typescript/📋️project.json` (around line 606 onward).

**(2) How the shell discovers and dials the bridge**

- Gateway side, `/Users/ueli/Documents/semio/🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🛰️rendezvous/🦀️.rs`:
  - It binds a loopback `/bridge` listener and writes `~/.semio/agent/bridge/offers/<pid>.json` (or `$S_AGENT_BRIDGE_DIR`) with mode 0600, atomically. The file is removed on exit.
  - Offer fields, exactly these eight: `schemaVersion` (2), `url` (`ws://127.0.0.1:<port>/bridge`), `admissionProof`, `principal`, `pid`, `publishedAtMs`, `scope`.
  - `scope` is `{kind:"local"}` for a folder gateway, or `{kind:"hub", hubOrigin, spaceId}` for a hub-bound one.
  - The proof is random per process. It is not the hub credential.
- Dev server side, `/Users/ueli/Documents/semio/🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🔌️vite-plugins/🛰️agent-bridge-rendezvous/🟦️.ts`:
  - The plugin is applied in serve mode only (`builder/🌐️vite/🟦️.ts:218`). It writes its own session record to `sessions/<pid>.json`.
  - It serves `GET /__semio/agent-bridge` (with optional `hub`, `space`, `agents` query parameters). It returns the newest live offer that matches the scope, or `{offered:false}`. It always answers 200, except that a 404 or 410 means no supervisor.
  - Liveness is checked by pid only (`processPidExistsV1`).
- Shell side, `/Users/ueli/Documents/semio/🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🔗️AgentBridge/🛰️offer/🟦️.ts`:
  - `probeAgentBridgeOffer` fetches the endpoint. `parseAgentBridgeOffer` admits only `ws:`/`wss:` on 127.0.0.1, localhost or ::1, with no query, hash or userinfo.
  - The dial is in `.../AgentBridge/🔸️part2/🟦️.tsx:164`: `new WebSocket(url, ["semio.mcp.bridge.v1", admissionProof])`. The proof travels in the subprotocol, not the URL.
  - The gateway checks that subprotocol in `/Users/ueli/Documents/semio/🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🚚️transport/📬️http-dispatch/🦀️.rs:175-184`.
- Same-user check: there is no uid check. Both sides use `$HOME/.semio/agent/bridge` (per user), the offer file is 0600, and the offer is removed when the gateway dies. A hub-scoped offer is served only to a shell open on that hub and space whose human delegated that agent. A local offer goes to any shell of this user.
- Observation: the dev server hands the admission proof to any local HTTP client that can reach its port. The response has no CORS headers, so a cross-origin page cannot read it, but local processes can.

**(3) Prerequisites**

- `VITE_SEMIO_AGENT_BRIDGE_OFFER` is set to "1" automatically when the build command is `serve` (`builder/🌐️vite/🟦️.ts:249`). Nothing to set by hand.
- The first `playground:s` start activates the shell and compiles every plugin to WebAssembly, which takes tens of minutes. Later starts take seconds (`README.md:145-148`). Run `workspace:setup` first.
- Optional env: `SEMIO_RENDERER` (default react), `SEMIO_PLUGIN`, `SEMIO_BRAND`, `S_AGENT_BRIDGE_DIR` (pin both sides to one rendezvous directory; `rendezvous/🦀️.rs:32`, `README.md:547`).
- `SEMIO_LANGUAGE` is used only by the journey runner for en/de command lines (`/Users/ueli/Documents/semio/🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🧪️testing/🧭️journeys/🏃️execution/🟦️.ts:25-28`). I found no effect on the bridge.
- The gateway must be running with its own offer. Your MCP client's `.mcp.json` `semio` entry starts it in stdio mode. The stdio gateway publishes its offer after the workspace opens (`/Users/ueli/Documents/semio/🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🦀️.rs:604-640`). Note that `README.md:190-194` says it binds nothing without a live session. The code I read binds unless `--no-bridge`, so the two disagree.

**(4) Dialing without user interaction**

Yes, once the page is open. `useDiscoveredAgentBridgeConfig` (`.../AgentBridge/🟢️shared/🟦️.tsx:23-60`) polls the endpoint from boot, every 2 s, doubling to 30 s while no offer stands, then every 30 s. When the offer changes, the socket effect dials and sends `hello`. Discovery is skipped when the page has published origins, and it is off unless the build declares the endpoint. I did not verify which React root mounts `useAgentBridge`; the code path is automatic.