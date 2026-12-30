import assert from "node:assert/strict";
import { mkdir, readFile, writeFile } from "node:fs/promises";
import { createRequire } from "node:module";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";

const plugin = resolve("✏️s/🔌️plugins/📑️tender");
const fromPlugin = (file) => pathToFileURL(resolve(plugin, file));
const load = (file) => import(fromPlugin("formats/" + file + ".ts"));
const [{ applySiaBid }, { applySiaSetBid, applySiaReplies }, { writeSia, writeCrbx, readCrbx, readSiaBytes }, { readSiaSet, writeSiaSet }, { readReplies, writeReplies }, { prepareSiaBid }] =
  await Promise.all(["sia-bid", "sia-set-bid", "sia", "sia-set", "sia-replies", "sia-offer"].map(load));
const { totals } = await import(fromPlugin("model.ts"));
const { unzipSync } = createRequire(fromPlugin("package.json"))("fflate");
const json = async (file) => JSON.parse(await readFile(fromPlugin(file), "utf8"));
const [single, mixed, source, reply] = await Promise.all([
  json("🧪️tests/sia-bid.json"), json("🧪️tests/sia-set-bid.json"),
  json("🗿️artifacts/🧪️exchange/sia-basic.expected.json"), json("🧪️tests/sia-reply-comparison.json"),
]);
const path = (folder, name) => new URL("./🗑️generated/" + folder + "/" + name, import.meta.url);
const encoder = new TextEncoder();
const legacy = (bytes) => encoder.encode(new TextDecoder().decode(bytes).replace("CRBX1721", "451-92  "));
const unprice = (doc) => ({ ...doc, items: doc.items.map((row) => ({ ...row, price: 0 })) });
const price = (doc, amounts, key) => ({
  ...doc, items: doc.items.map((row) => ({ ...row, price: amounts[row[key]] ?? row.price })),
});
const singleOffer = price({ ...source, tax: single.rates.offer }, single.prices, "code");
const singleRequest = unprice(source);
const mixedOffer = price(mixed.base, mixed.prices, "id");
const mixedRequest = unprice(mixed.base);
const expected = new Map([
  ["e1s", singleOffer], ["01s", singleOffer], ["crbx", singleOffer], ["sia.zip", mixedOffer],
]);
const decoder = new Map([
  ["e1s", readSiaBytes], ["01s", readSiaBytes], ["crbx", readCrbx], ["sia.zip", readSiaSet],
]);
const binaries = ["e1s", "crbx", "sia.zip"];
const save = (folder, name, data) => writeFile(path(folder, name), data);
const read = (folder, name) => readFile(path(folder, name));
const totalsMatch = (doc, cents) => {
  const { netCents: net, taxCents: tax, grossCents: gross } = totals(doc);
  assert.deepEqual({ net, tax, gross }, cents);
};

async function verifyPair(folder, extension, bidderFolder = folder) {
  const invite = "invite." + extension;
  const submit = "submit." + extension;
  const request = { name: invite, bytes: await read(folder, invite) };
  const offer = await read(bidderFolder, submit);
  const base = await decoder.get(extension)(request.bytes);
  const isSet = extension === "sia.zip";
  const apply = isSet
    ? (candidate) => applySiaSetBid(base, candidate, request)
    : (candidate) => applySiaBid(base, candidate, submit, request);
  assert.ok(base.items.every((row) => row.price === 0));
  const result = await apply(offer);
  assert.deepEqual(result, expected.get(extension));
  totalsMatch(result, isSet ? mixed.cents : single.cents);
  await assert.rejects(apply(request.bytes));
  await assert.rejects(apply(offer.subarray(0, Math.floor(offer.length / 2))));
}

async function generate() {
  const folder = "swiss-browser";
  await mkdir(path(folder, ""), { recursive: true });
  for (const [extension, invite] of [
    ["e1s", encoder.encode(writeSia(singleRequest))], ["crbx", writeCrbx(singleRequest)],
    ["sia.zip", writeSiaSet(mixedRequest)],
  ]) {
    await save(folder, "invite." + extension, invite);
    await save(folder, "submit." + extension, await prepareSiaBid(expected.get(extension), extension));
    await verifyPair(folder, extension);
  }
  for (const stem of ["invite", "submit"]) {
    await save(folder, stem + ".01s", legacy(await read(folder, stem + ".e1s")));
  }
  await verifyPair(folder, "01s");

  const rateArchive = unzipSync(await read(folder, "submit.sia.zip"));
  const parts = mixed.parts.map(({ name, rate }, index) => {
    const member = reply.members[index];
    const bytes = member.endsWith(".e1s") ? unzipSync(rateArchive[name])["SIAFILE.e1s"] : rateArchive[name];
    return { name: member, rate, bytes };
  });
  const retained = { name: "invite.sia.zip", bytes: await read(folder, "invite.sia.zip") };
  const archive = writeReplies(reply.bidder, parts);
  const split = await readReplies(archive);
  assert.equal(split.bidder, reply.bidder);
  assert.deepEqual(split.parts, parts);
  const doc = await applySiaReplies(mixed.base, split.parts, retained);
  assert.deepEqual(doc, mixedOffer);
  totalsMatch(doc, mixed.cents);
  await assert.rejects(applySiaReplies(mixed.base, parts.slice(1), retained));
  await save(folder, "submit.bid.zip", archive);
  await save(folder, "incomplete.bid.zip", writeReplies(reply.bidder, parts.slice(1)));
  console.log("Browser reproduced single-rate, mixed-rate, legacy and separate Swiss replies");
}

const mode = process.argv[2];
if (mode === "generate") {
  await generate();
} else if (mode === "native") {
  for (const extension of binaries) {
    await verifyPair("edited", extension);
    await verifyPair("edited", extension, "swiss-browser");
    await verifyPair("swiss-browser", extension, "edited");
  }
  console.log("Browser verified native and browser combinations of E1S, CRBX and mixed-rate requests and replies");
} else {
  throw new Error("Specify generate or native");
}
