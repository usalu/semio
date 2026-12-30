/** 🖼️ Exposes the current Clipboard and Browser Original custody boundaries using one exact PNG. */
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { blake3 } from "@noble/hashes/blake3.js";
import sharp from "sharp";
import { browserBlobStore } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/🧱️blob-cache/🗄️store/🟦️.ts";
import { IndexedDbDouble } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/🧱️blob-cache/🧪️tests/🗄️indexeddb-double/🟦️.ts";
import { browserDocumentOriginals, DOCUMENT_ORIGINAL_GRACE_MS, DOCUMENT_ORIGINAL_MISSING } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🗄️document-originals/🟦️.ts";
import { pasteActionWithRetainedFragment } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🪟️window-panes/📋️clipboard-activation/🟦️.ts";

const fixture = JSON.parse(await readFile(new URL("./layout-original-clipboard-custody.json", import.meta.url), "utf8"));
const pngLaw = JSON.parse(await readFile(new URL(fixture.imageFixture, import.meta.url), "utf8"));
const bytes = Buffer.from(pngLaw.cases[fixture.imageCase].dataUrl.split(",")[1], "base64");
const picture = await sharp(bytes).metadata();
assert.deepEqual([picture.format, picture.width, picture.height], ["png", ...pngLaw.dimensions]);
const hash = "blake3:" + Buffer.from(blake3(bytes)).toString("hex");
const link = { id: fixture.link, path: "original.png", hash, width: picture.width, height: picture.height, dpi: 72, colorProfile: null, state: "ready", proxyDataUrl: null };
const frame = { kind: "image", id: "frame-original", layerId: "layer-1", bounds: { x: 0, y: 0, w: 40, h: 40, rotation: 0 }, locked: null, visible: null, linkId: link.id };
const packet = { schema: fixture.schema, frames: [frame], stories: [], links: [link], paragraphStyles: [], characterStyles: [], groups: [] };
const retained = { schema: fixture.schema, sourceApp: "layout", dslText: JSON.stringify(packet) };
const explicit = { ...retained };
const address = { commandId: "paste", owner: { app: { pluginId: "layout", appId: "layout" } } };
for (const row of fixture.clipboardSelection) {
  const action = { action: "paste", commandAddress: address, args: row.explicit ? { fragment: explicit } : {} };
  const effective = pasteActionWithRetainedFragment(action, retained, row.systemText === "matching" ? retained.dslText : "external text").args.fragment;
  if (row.expected === "external") assert.equal(effective.schema, "text.plain", row.name);
  else assert.equal(effective, row.expected === "explicit" ? explicit : retained, row.name);
  assert.deepEqual(Object.keys(effective).sort(), row.expected === "external" ?
    ["dslText", "label", "mediaType", "schema", "sourceApp"] : ["dslText", "schema", "sourceApp"], row.name);
}

const signal = new AbortController().signal;
const selector = { linkId: fixture.link, hash };
for (const row of fixture.storeLifecycle) {
  let saved = [fixture.source, fixture.destination], clock = 1;
  const owners = { saved: async () => saved, open: async () => [], claim: () => undefined };
  const make = double => browserDocumentOriginals(() => browserBlobStore({ factory: double.factory, now: () => clock }), owners, () => clock);
  const a = new IndexedDbDouble();
  const donor = make(a), destination = make(row.sharedProfile ? a : new IndexedDbDouble());
  assert.equal(await donor.keeperFor(fixture.source).keep(new Blob([bytes]), "image/png", { signal, progress: () => {} }), hash.slice(7));
  if (row.readBeforeDonorGone) (await destination.portFor(fixture.destination).open(selector, signal)).cancel();
  saved = [fixture.destination];
  await donor.collect();
  clock += DOCUMENT_ORIGINAL_GRACE_MS + 1;
  await donor.collect();
  if (row.expectedAfterGrace === "missing") {
    await assert.rejects(destination.portFor(fixture.destination).open(selector, signal), { message: DOCUMENT_ORIGINAL_MISSING }, row.name);
  } else {
    const source = await destination.portFor(fixture.destination).open(selector, signal);
    const copied = await source.read(0, source.length, signal);
    assert.deepEqual(Buffer.from(copied), bytes, row.name);
    assert.equal("blake3:" + Buffer.from(blake3(copied)).toString("hex"), selector.hash, row.name);
    source.cancel();
  }
}
console.log(JSON.stringify({ routedFragments: fixture.clipboardSelection.length, custodyCases: fixture.storeLifecycle.length, image: hash }));
