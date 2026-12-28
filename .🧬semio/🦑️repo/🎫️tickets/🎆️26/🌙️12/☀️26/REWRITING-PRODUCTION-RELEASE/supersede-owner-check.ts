import { readFile } from "node:fs/promises";
import assert from "node:assert/strict";
import Ajv from "ajv";
const { captureSupersedeTargetV1, deliverSupersedeArchiveV1 } = await import(process.cwd() + "/🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🧊️static-site/🚧️supersede/owner.ts");
const cases = JSON.parse(await readFile(new URL("./supersede-owner-fixture.json", import.meta.url), "utf8"));
const actual = {};
for (const { id } of cases) {
  let alive = true, count = 0;
  let identity = { app_instance_id: 7, parent_document_id: "document-a", revision: 1 };
  const ports = { name: "test", instanceId: 7, alive: () => alive, identity: async () => ({ ...identity }), atRisk: async () => false, save: async () => "saved" };
  try {
    if (id === "wrong-instance") identity.app_instance_id = 8;
    if (id === "retired-during-identity") ports.identity = async () => { alive = false; return identity; };
    if (id === "abort-during-final-check" || id === "successful-delivery") {
      const controller = new AbortController();
      const events = [];
      const promise = deliverSupersedeArchiveV1(async () => { if (id === "abort-during-final-check") controller.abort(); return true; }, () => { queueMicrotask(() => events.push("microtask")); return true; }, controller.signal, () => { count++; events.push("delivered"); });
      await promise.then(() => events.push("settled"));
      actual[id] = { deliveries: count, synchronous: events.join(",") === "delivered,microtask,settled" };
    } else {
      const target = await captureSupersedeTargetV1(ports);
      if (id === "same-document") identity.revision = 2;
      if (id === "changed-document") identity.parent_document_id = "document-b";
      actual[id] = { current: await target.current() };
    }
  } catch (error) {
    actual[id] = id === "abort-during-final-check" ? { error: error.name, deliveries: count } : { error: error.message };
  }
}
const ajv = new Ajv();
for (const row of cases) {
  assert.deepEqual(actual[row.id], row.expected, row.id);
  const validate = ajv.compile({ const: row.expected });
  assert.equal(validate(actual[row.id]), true, JSON.stringify(validate.errors));
}
console.log(JSON.stringify({ cases: cases.length, actual }));
