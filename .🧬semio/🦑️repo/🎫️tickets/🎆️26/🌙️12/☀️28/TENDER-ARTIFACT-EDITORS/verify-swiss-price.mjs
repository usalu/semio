import assert from "node:assert/strict";
import { readFile, mkdir, writeFile } from "node:fs/promises";
import { createRequire } from "node:module";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";

const plugin = resolve("✏️s/🔌️plugins/📑️tender");
const { zipSync, unzipSync } = createRequire(resolve(plugin, "build.mjs"))("fflate");
const { readSia } = await import(pathToFileURL(resolve(plugin, "formats/sia.ts")));
const { applySiaBid } = await import(pathToFileURL(resolve(plugin, "formats/sia-bid.ts")));
const scratch = new URL("🗑️generated/swiss-price/", import.meta.url);
const fixture = JSON.parse(await readFile(resolve(plugin, "🧪️tests/sia-bid.json"), "utf8"));
const source = await readFile(resolve(plugin, "🧪️tests", fixture.source), "utf8");
const doc = readSia(source);
const request = { ...doc, client: "Stadt Zürich", items: doc.items.map(row => ({ ...row, id: "request-" + row.id, price: 0 })) };
const expected = { ...request, tax: fixture.rates.offer, items: request.items.map(row => ({ ...row, price: fixture.prices[row.code] ?? row.price })) };

if (process.argv[2] === "prepare") {
  await mkdir(scratch, { recursive: true });
  const reply = source.replace("F+000000001985", "A+000000000000")
    .replace("F+000000010000", "A+000000002137")
    .replace("+000810", "+000770");
  await writeFile(new URL("browser.crbx", scratch), zipSync({ "SIAFILE.e1s": new TextEncoder().encode(reply) }));
} else {
  for (const suffix of ["e1s", "crbx"]) {
    const name = "native." + suffix;
    const bid = await readFile(new URL(name, scratch));
    const retained = { name: "request." + suffix, bytes: await readFile(new URL("request." + suffix, scratch)) };
    assert.deepEqual(await applySiaBid(request, bid, name, retained), expected);
    const wire = suffix === "crbx" ? unzipSync(bid)["SIAFILE.e1s"] : bid;
    const amounts = new TextDecoder().decode(wire).split(/\r?\n/u).filter(line => line.startsWith("G") && line[41] === "6");
    assert.deepEqual(amounts.map(line => line.slice(60, 74)), ["A+000000000000", "A+000000002137"]);
    console.log("Browser verified native " + suffix + " prices and source binding");
  }
}
