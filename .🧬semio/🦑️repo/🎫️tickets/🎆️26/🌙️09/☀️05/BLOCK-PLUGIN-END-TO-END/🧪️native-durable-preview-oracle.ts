import { deepStrictEqual, equal } from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { blake3 } from "@noble/hashes/blake3.js";

const fixture = JSON.parse(await readFile(new URL("../../../../../../../🧰️framework/🔨️modules/📁️filesystem/🫙️blob-folder/🧪️tests/🧫️fixtures/📥️owned-source.json", import.meta.url), "utf8"));
const scenario = fixture.scenarios.find((row: { name: string }) => row.name === "preview-reopen-bounded");
const original = Uint8Array.from(scenario.bytes);
const root = Buffer.from(blake3(original)).toString("hex");
const buckets = new Map([
  [scenario.sourceBeforeSave, new Map([[root, original]])],
  [scenario.sourceAfterSave, new Map<string, Uint8Array>()],
]);
const lookup = (order: string[]) => order
  .map(source => buckets.get(source)?.get(root))
  .find(bytes => bytes && bytes.length < scenario.overExtent && Buffer.from(blake3(bytes)).toString("hex") === root);
const before = [scenario.sourceBeforeSave, scenario.sourceAfterSave];
deepStrictEqual(lookup(before), original);
buckets.get(scenario.sourceBeforeSave)!.set(root, new Uint8Array(scenario.overExtent));
equal(lookup(before), undefined);
buckets.get(scenario.sourceAfterSave)!.set(root, Uint8Array.from(original));
deepStrictEqual(lookup(before), original);
buckets.delete(scenario.sourceBeforeSave);
deepStrictEqual(lookup([scenario.sourceAfterSave]), original);
equal(lookup(["unrelated folder"]), undefined);
console.log("Native durable-preview fixture preserves bounded exact bytes across save and reopening; independent BLAKE3 verified.");
