/** 🌍 Verifies the pinned Pages payload through the configured public host at a GitHub Pages edge. */
import { createHash } from "node:crypto";
import { resolve4 } from "node:dns/promises";
import { readFile, stat } from "node:fs/promises";
import { Agent, get } from "node:http";
import { extname, join } from "node:path";

const [checkout] = process.argv.slice(2);
const custom = "pdf.semio-tech.com";
const platform = "usalu.github.io";
const name = (await readFile(join(checkout, "CNAME"), "utf8")).trim();
if (name !== custom) throw Error("The checkout does not declare the verified deployment host");
const recorded = JSON.parse(await readFile(join(checkout, ".semio-pdf-pages.json"), "utf8"));
const inventory = Object.fromEntries(Object.entries(recorded).map(([asset, digest]) => [asset, String(digest).replace(/^retained:/u, "")]));
if (typeof inventory !== "object" || inventory === null || Array.isArray(inventory) || !inventory["index.html"]) throw Error("Invalid deployment inventory");
const assetTypes = new Set([".bin", ".css", ".ts", ".gif", ".html", ".ico", ".jpeg", ".jpg", ".js", ".json", ".mjs", ".nojekyll", ".otf", ".png", ".semio", ".svg", ".ttf", ".wasm", ".webp", ".woff", ".woff2", ".xml"]);
for (const [asset, digest] of Object.entries(inventory)) {
  if (asset.split("/").some(part => !part || part === "." || part === ".." || part.includes("\\") || part.includes("\0"))
      || !/^[a-f0-9]{64}$/u.test(digest) || (!["CNAME", ".nojekyll"].includes(asset) && !assetTypes.has(extname(asset)))) {
    throw Error("Unexpected inventory asset " + asset);
  }
}
const [edge] = await resolve4(platform);
const agent = new Agent({ keepAlive: true, maxSockets: 4 });
const cases = Object.keys(inventory).map(asset => ({
  asset, route: "/" + asset.split("/").map(encodeURIComponent).join("/"),
}));
cases.push({ asset: "index.html", route: "/" });
const rows = [];
try {
  for (let at = 0; at < cases.length; at += 4) {
    await Promise.all(cases.slice(at, at + 4).map(async ({ asset, route }) => {
      const expected = (await stat(join(checkout, asset))).size;
      const result = await new Promise(resolve => {
        const request = get({
          agent, host: edge, port: 80, path: route,
          headers: { host: custom, "accept-encoding": "identity" }, signal: AbortSignal.timeout(15000),
        }, response => {
          const hash = createHash("sha256");
          let size = 0;
          response.on("data", chunk => {
            size += chunk.length;
            if (size > expected) response.destroy(Error("Excess response bytes"));
            else hash.update(chunk);
          });
          response.on("error", error => resolve({ status: response.statusCode, error: error.message, size }));
          response.on("end", () => resolve({
            status: response.statusCode, size, type: response.headers["content-type"],
            match: size === expected && hash.digest("hex") === inventory[asset],
          }));
        });
        request.on("error", error => resolve({ error: error.code ?? error.message }));
      });
      rows.push({ asset, route, ...result });
    }));
  }
} finally {
  agent.destroy();
}
const criticalType = { ".html": /^(text\/html)(?:;|$)/, ".js": /^(text|application)\/javascript(?:;|$)/, ".mjs": /^(text|application)\/javascript(?:;|$)/, ".css": /^text\/css(?:;|$)/, ".wasm": /^application\/wasm(?:;|$)/ };
const bad = rows.filter(row => row.status !== 200 || !row.match || (criticalType[extname(row.asset)] && !criticalType[extname(row.asset)].test(row.type ?? "")));
const total = rows.filter(row => row.route !== "/" && row.match).reduce((sum, row) => sum + row.size, 0);
console.log(JSON.stringify({ custom, edge, pass: bad.length === 0, routes: rows.length, assets: rows.length - 1, bytes: total, bad }, null, 2));
if (bad.length) process.exitCode = 1;
