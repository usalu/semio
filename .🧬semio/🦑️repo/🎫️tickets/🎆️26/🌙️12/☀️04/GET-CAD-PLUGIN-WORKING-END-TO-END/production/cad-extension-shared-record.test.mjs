/** 🧾️ Checks the source-owned installer record with the independent roster schema. */
import assert from "node:assert/strict";
import Ajv from "ajv";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import components from "./cad-release-components.json" with { type: "json" };
import cases from "./cad-extension-install-record.instances.json" with { type: "json" };

const root = process.cwd();
const plugin = join(root, "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin");
const { decodePackValue, encodePackValue, packValueToExactJson } = await import(join(root, "🧰️framework/🔨️modules/🎁️packs/🟦️.ts"));
const metadata = await import(join(plugin, "🏪️store/📥️installation/🏷️metadata/🟦️.ts"));
assert.equal(typeof metadata.createInstalledExtensionRecordV1, "function", "The production store owns installed record construction");
const { createInstalledExtensionRecordV1: createRecord } = metadata;
const parse = path => JSON.parse(readFileSync(path, "utf8"));
const channel = parse(join(root, "🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🔖️channel-version/📌️pin/🔣️.json"));
const label = parse(join(root, "🧰️framework/🔨️modules/🖱️ui/🌐️locale/🧬️schema/🏷️localized-label/🔣️.json"));
const roster = parse(join(plugin, "🏪️store/📥️installation/🧬️schema/📇️roster/🔣️.json"));
const schema = new Ajv().addSchema(label);
const validate = schema.compile(roster);
const inputs = cases.map(({ id }) => {
  const { owner, directory, extends: extendsHost } = components[id];
  const source = decodePackValue(readFileSync(join(root, owner, "🛂️.descriptor.semio")));
  const descriptor = { ...source, executionProtocol: { appChannelVersion: channel.channelVersion } };
  return {
    jsonBytes: Buffer.from(JSON.stringify(packValueToExactJson(descriptor))),
    packBytes: encodePackValue(descriptor),
    pluginId: id,
    packageId: `semio:${id}`,
    extendsHost,
    directoryName: directory,
    packageHash: "b".repeat(64),
    installedAt: 123,
  };
});

const extensions = inputs.map(createRecord);
assert.ok(validate({ storeId: "0".repeat(32), revision: 1, extensions }), schema.errorsText(validate.errors));
for (const [index, { id, version, en, de }] of cases.entries()) {
  const record = extensions[index], input = inputs[index];
  assert.deepEqual(record, {
    extensionId: id, version, label: { native: { en, de }, reuse: { en, de } },
    directoryName: input.directoryName, extends: "cad", moduleUrl: `/🧩️extension-modules/${input.directoryName}/🌉️bridge.js`,
    packageHash: input.packageHash, installedAt: input.installedAt,
  });
}
const [first, second] = inputs;
const source = decodePackValue(first.packBytes);
const noVersion = { ...source, manifest: { ...source.manifest, version: "" } };
for (const change of [
  { pluginId: second.pluginId }, { packageId: second.packageId }, { extendsHost: "other" },
  { packBytes: second.packBytes }, { directoryName: "../invalid" }, { packageHash: "bad" }, { installedAt: 0 },
  { jsonBytes: Buffer.from(JSON.stringify(packValueToExactJson(noVersion))), packBytes: encodePackValue(noVersion) },
]) assert.throws(() => createRecord({ ...first, ...change }));
console.log("Four shared CAD records validated independently; eight bad inputs refused");
