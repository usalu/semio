import { createServer } from "node:http";
import { appendFileSync } from "node:fs";
const out = process.argv[2];
createServer((req, res) => {
  const m = new URL(req.url, "http://x").searchParams.get("m");
  if (m) appendFileSync(out, `${Date.now()} ${m}\n`);
  res.writeHead(200, { "access-control-allow-origin": "*" });
  res.end("ok");
}).listen(6099, "127.0.0.1");
