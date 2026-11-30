import { createServer } from "node:http";
import { join } from "node:path";

/** 🔌️ Severable link relay for the live presence journey: the dev-collaboration harness relay in front of the hub, plus a loopback control port (`GET /cut/<ms>`) the journey calls to cut the link for real. Prints `relay <url>` once ready.
 * Usage: `S_RELAY_HUB=http://127.0.0.1:8789 S_RELAY_CONTROL=8791 bun presence-live-relay.ts` from the workspace root.
 * @see ./journey-collaboration.ts
 * @see ../../../../../../../🌎️hub/🧪️tests/🤝️dev-collaboration/⚙️constants-relay-and-recorder/🟦️.ts */
const root = process.cwd();
const { collabStartLinkRelay } = await import(join(root, "🌎️hub/🧪️tests/🤝️dev-collaboration/⚙️constants-relay-and-recorder/🟦️.ts"));
const relay = await collabStartLinkRelay(process.env.S_RELAY_HUB ?? "http://127.0.0.1:8789");
const control = Number(process.env.S_RELAY_CONTROL ?? 8791);
createServer((request, response) => {
  const cut = /^\/cut\/(\d{1,6})$/u.exec(request.url ?? "");
  if (cut === null) { response.writeHead(404).end(); return; }
  relay.cut(Number(cut[1]));
  response.writeHead(200).end("cut");
}).listen(control, "127.0.0.1", () => console.log(`relay ${relay.url} control ${control}`));
