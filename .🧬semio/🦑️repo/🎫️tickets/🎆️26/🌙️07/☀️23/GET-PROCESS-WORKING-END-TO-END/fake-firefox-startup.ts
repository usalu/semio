/** 🧪 Supplies deterministic BiDi startup replies without a browser. */
import { appendFileSync, mkdirSync, writeFileSync } from "node:fs";
const port = Number(process.argv.find(arg => arg.startsWith("--remote-debugging-port="))?.split("=")[1]);
const profile = process.argv[process.argv.indexOf("--profile") + 1];
writeFileSync(process.env.FAKE_IDENTITY!, JSON.stringify({ pid: process.pid, profile }));
let preload = 0;
Bun.serve({
  hostname: "127.0.0.1", port,
  fetch(request, server) { return server.upgrade(request) ? undefined : new Response("not websocket", { status: 400 }); },
  websocket: {
    message(socket, message) {
      const command = JSON.parse(String(message));
      const method = command.method as string;
      if (method === "script.addPreloadScript") preload++;
      const phase = method === "session.new" ? "session-new" : method === "session.subscribe" ? "session-subscribe" : method === "browsingContext.getTree" ? "context-tree" : method === "browsingContext.setViewport" ? "viewport" : method === "script.addPreloadScript" ? (preload === 1 ? "user-preload" : "hmr-preload") : method === "browsingContext.navigate" ? "navigate" : method;
      appendFileSync(process.env.FAKE_BIDI_LOG!, `${phase}\n`);
      if (process.env.FAKE_BIDI_ERROR === "crash") {
        mkdirSync(`${profile}/crash-data/pending`, { recursive: true });
        writeFileSync(`${profile}/crash-data/pending/marker`, process.env.FAKE_IDENTITY!);
        process.exit(41);
      }
      if (process.env.FAKE_BIDI_ERROR === "bad-json") socket.send("not-json");
      else if (phase === process.env.FAKE_BIDI_ERROR) socket.send(JSON.stringify({ id: command.id, type: "error", error: "invalid argument", message: "rejected" }));
      else socket.send(JSON.stringify({ id: command.id, type: "success", result: method === "browsingContext.getTree" ? { contexts: process.env.FAKE_BIDI_ERROR === "empty-tree" ? [] : [{ context: "fake" }] } : {} }));
    },
  },
});
