/** 🧪️ Checks the actual activation producer against the independent extension roster schema. */
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { mkdtempSync, mkdirSync, readFileSync, readdirSync, rmSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { spawnSync } from "node:child_process";
import Ajv from "ajv";
import components from "./cad-release-components.json" with { type: "json" };
import cases from "./cad-extension-install-record.instances.json" with { type: "json" };

const root = process.cwd();
const { decodePackValue, encodePackValue, packValueToExactJson } = await import(join(root, "🧰️framework/🔨️modules/🎁️packs/🟦️.ts"));
const channel = JSON.parse(readFileSync(join(root, "🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🔖️channel-version/📌️pin/🔣️.json"), "utf8"));
const generated = resolve(import.meta.dirname, "../🗑️generated");
const roster = JSON.parse(readFileSync(join(root, "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🏪️store/📥️installation/🧬️schema/📇️roster/🔣️.json"), "utf8"));
const label = JSON.parse(readFileSync(join(root, "🧰️framework/🔨️modules/🖱️ui/🌐️locale/🧬️schema/🏷️localized-label/🔣️.json"), "utf8"));
const schema = new Ajv().addSchema(label);
const validate = schema.compile(roster);
mkdirSync(generated, { recursive: true });
const instance = mkdtempSync(join(generated, "e-"));
try {
  for (const { owner, directory } of Object.values(components)) {
    const path = join(instance, "modules", directory);
    mkdirSync(path, { recursive: true });
    writeFileSync(join(path, "🌉️bridge.js"), "export const test = true;\n");
    const source = decodePackValue(readFileSync(join(root, owner, "🛂️.descriptor.semio")));
    const descriptor = { ...source, executionProtocol: { appChannelVersion: channel.channelVersion } };
    writeFileSync(join(path, "🔣️.json"), JSON.stringify(packValueToExactJson(descriptor)));
    writeFileSync(join(path, "🛂️.descriptor.semio"), encodePackValue(descriptor));
    if (directory === components[cases[0].id].directory) writeFileSync(join(path, "asset.bin"), Buffer.alloc(256 * 1024 + 19, 27));
  }
  const activation = spawnSync("repo", ["tools", "exec", "--light", "bun", "--", join(import.meta.dirname, "boot-live.ts"), "activate"], {
    encoding: "utf8",
    env: { ...process.env, BOOT_LIVE_ROOT: root, BOOT_SOURCE_ROOT: root, BOOT_INSTANCE: instance },
  });
  assert.equal(activation.status, 0, activation.stdout + activation.stderr);
  const extensions = cases.map(row => {
    const dir = components[row.id].directory;
    return JSON.parse(readFileSync(join(instance, "extensions", dir, "📥️install.json"), "utf8"));
  });
  assert.ok(validate({ storeId: "0".repeat(32), revision: 1, extensions }), schema.errorsText(validate.errors));
  for (const [index, { id, version, en, de }] of cases.entries()) {
    const record = extensions[index];
    assert.equal(record.extensionId, id);
    assert.equal(record.extends, "cad");
    assert.equal(record.version, version);
    assert.deepEqual(record.label, { native: { en, de }, reuse: { en, de } });
    const module = join(instance, "modules", components[id].directory);
    const digest = createHash("sha256");
    for (const name of readdirSync(module).sort()) digest.update(name).update(readFileSync(join(module, name)));
    assert.equal(record.packageHash, digest.digest("hex"));
  }
  console.log(`Validated ${extensions.length} localized installation records with exact descriptor versions`);
} finally {
  rmSync(instance, { recursive: true, force: true });
}
