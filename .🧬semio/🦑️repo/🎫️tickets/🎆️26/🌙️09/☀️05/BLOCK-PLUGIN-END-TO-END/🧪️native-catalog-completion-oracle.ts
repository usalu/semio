import { deepStrictEqual, equal, ok } from "node:assert/strict";
import { readFile } from "node:fs/promises";
import Ajv2020 from "ajv/dist/2020";

const law = JSON.parse(await readFile(new URL("../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/📂️shell-doc-open/🧪️tests/catalog-read-handoff.json", import.meta.url), "utf8"));
const unsigned = { type: "integer", minimum: 1 };
const string = { type: "string", minLength: 1 };
ok(new Ajv2020().compile({
  type: "object", additionalProperties: false, required: ["plugin", "instance", "file", "pick", "binding", "replacementBinding", "states"],
  properties: { plugin: string, instance: unsigned, file: string, pick: string, binding: unsigned, replacementBinding: unsigned,
    states: { type: "array", uniqueItems: true, items: string } },
})(law));
const owner = JSON.stringify([law.plugin, law.instance]);
const current = new Map<string, symbol>();
const row = { owner, pick: law.pick, witness: Symbol("original"), mount: law.binding, cancelled: false };
current.set(row.pick, row.witness);
const finish = (source: typeof row, fromOwner: string, mount?: number) => source.witness !== current.get(source.pick)
  || source.owner !== fromOwner || source.mount !== mount ? undefined : (source.cancelled ? [] : [law.file]);
const derived: string[] = [];
if (finish(row, owner, law.binding)?.length === 1) derived.push("ready");
if (!finish(row, JSON.stringify([law.plugin, law.instance + 1]), law.binding)) derived.push("foreign-owner");
if (!finish(row, owner)) derived.push("retired-mount");
if (!finish(row, owner, law.replacementBinding)) derived.push("replacement-mount");
if (finish({ ...row, cancelled: true }, owner, law.binding)?.length === 0) derived.push("cancelled");
const replacement = { ...row, witness: Symbol("replacement") };
equal(replacement.pick, row.pick);
current.set(replacement.pick, replacement.witness);
if (!finish(row, owner, law.binding)) derived.push("retired-old-witness");
if (finish(replacement, owner, law.binding)?.length === 1) derived.push("ready-replacement");
deepStrictEqual(derived, law.states);
console.log("Native completion fixture verifies exact owner, mount and witness, including cancellation after a ready result.");
