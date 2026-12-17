import { readFile } from "node:fs/promises";

const [url, token] = process.argv.slice(2);
if (!url || !token) throw new Error("Usage: node mounted-http-oracle.mjs <mcp-url> <bearer-token>");
const fixture = JSON.parse(await readFile(new URL("./mounted-http.json", import.meta.url), "utf8"));
const response = await fetch(url, {
  method: "POST",
  headers: { authorization: `Bearer ${token}`, "content-type": "application/json" },
  body: JSON.stringify(fixture.cancel),
  signal: AbortSignal.timeout(10000),
});
if (response.status !== fixture.cancelStatus) throw new Error(`Expected ${fixture.cancelStatus}, got ${response.status}`);
await response.arrayBuffer();
process.stdout.write(`${response.status}\n`);
