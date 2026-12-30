import assert from "node:assert/strict";
import { servePagesStatic } from "./serve-pages-static.ts";
const server = await servePagesStatic(process.argv[2]!);
const url = server.url.href;
try {
  assert.match(url, /^http:\/\/127\.0\.0\.1:\d+\/$/);
  assert.equal((await fetch(url)).status, 200);
} finally { server.stop(true); }
await assert.rejects(fetch(url));
console.log("loopback static server starts, serves, and closes");
