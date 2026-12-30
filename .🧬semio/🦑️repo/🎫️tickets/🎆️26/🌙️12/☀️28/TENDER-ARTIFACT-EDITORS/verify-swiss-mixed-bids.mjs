import assert from "node:assert/strict";
import { mkdir, readFile, writeFile } from "node:fs/promises";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { createRequire } from "node:module";

const plugin = resolve("✏️s/🔌️plugins/📑️tender");
const scratch = new URL("./🗑️generated/swiss-mixed-check/", import.meta.url);
const file = (name) => new URL(name, scratch);
const { zipSync, unzipSync } = createRequire(resolve(plugin, "test.mjs"))("fflate");
const [{ writeSiaSet }, { prepareSiaBid }, { writeReplies }, { applySiaSetBid, applySiaReplies }] = await Promise.all(
  ["sia-set", "sia-offer", "sia-replies", "sia-set-bid"].map(name => import(pathToFileURL(resolve(plugin, "formats", name + ".ts")))),
);
const { base, parts, prices } = JSON.parse(await readFile(resolve(plugin, "🧪️tests/sia-reply-match.json"), "utf8"));
const unpriced = { ...base, items: base.items.map(row => ({ ...row, price: 0 })) };
const offered = { ...base, items: base.items.map(row => ({ ...row, price: prices[row.id] ?? row.price })) };
const member = "SIAFILE.e1s";
const decoder = new TextDecoder();
const encoder = new TextEncoder();
const request = writeSiaSet(unpriced);
const archive = unzipSync(request);
const replies = parts.map(({ rate, name, signedCents }) => {
  const part = unzipSync(archive["vat-" + rate.toFixed(2) + ".crbx"]);
  const records = decoder.decode(part[member]).split("\r\n");
  const isAmount = line => line.startsWith("G") && line[41] === "6";
  assert.equal(records.filter(isAmount).length, 1);
  const bytes = encoder.encode(records.map(line => isAmount(line) ? line.slice(0, 60) + "A" + signedCents : line).join("\r\n"));
  return { rate, name, bytes: name.endsWith(".crbx") ? zipSync({ [member]: bytes }) : bytes };
});
const reply = writeReplies("Bieter Nord", replies.toReversed());

if (process.argv[2] === "prepare") {
  await mkdir(scratch, { recursive: true });
  await Promise.all([
    writeFile(file("browser-request.sia.zip"), request),
    writeFile(file("browser-offer.sia.zip"), await prepareSiaBid(offered, "sia.zip")),
    writeFile(file("browser-replies.bid.zip"), reply),
  ]);
} else {
  const request = { name: "native-request.sia.zip", bytes: await readFile(file("native-request.sia.zip")) };
  assert.deepEqual(await applySiaSetBid(base, await readFile(file("native-offer.sia.zip")), request), offered);
  assert.deepEqual(await applySiaReplies(base, replies, request), offered);
  console.log("Browser verified native request and priced set, including separate E1S, 01S and CRBX replies.");
}
