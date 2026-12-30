import { expect, test } from "bun:test";
import { createHash } from "node:crypto";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { SupersedeGateV1, librarySupersedeTargetV1, supersededForNewDocumentV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🧊️static-site/🚧️supersede/🟦️.ts";
import { captureSupersedeTargetV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🧊️static-site/🚧️supersede/owner.ts";
import { createBrowserDocumentActionsV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🗃️browser-documents/production-actions.ts";

const helper = resolve("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🧊️static-site/🚧️supersede/🟦️.ts");
if (createHash("sha256").update(readFileSync(helper)).digest("hex") !== "242ac50b2fe03d5ba72541ed9327a50dc7cdb612c0a6dd666cfa42547784535d") throw new Error("Unreviewed helper");

test("folder New queue waits for a canceled owner identity capture", async () => {
  let release!: () => void, started!: () => void, later!: () => void;
  const held = new Promise<void>(resolve => { release = resolve; });
  const entered = new Promise<void>(resolve => { started = resolve; });
  const second = new Promise<void>(resolve => { later = resolve; });
  let writes = 0, active = 0, peak = 0, calls = 0, firstSignal: AbortSignal | undefined;
  const gate = new SupersedeGateV1();
  let identities = 0;
  gate.connect({ capture: () => captureSupersedeTargetV1({ name: null, instanceId: 7, alive: () => true, identity: async () => { if (++identities === 1) { active++; peak = Math.max(peak, active); started(); await held; active--; } return { app_instance_id: 7, parent_document_id: "doc", base_revision: 1n }; }, atRisk: async () => false, save: async () => { writes++; return "saved"; } }) });
  const owner = { pluginId: "p", appId: "bim", instanceId: 7 };
  const actions = createBrowserDocumentActionsV1({ owner: () => owner, path: () => "/@browser", documents: () => [], documentPath: () => "", open: async () => {}, create: async signal => { calls++; if (calls === 1) firstSignal = signal; else later(); await supersededForNewDocumentV1(gate, () => 7, 7, signal); }, show: () => {}, missing: () => {}, failed: error => { throw error; }, schedule: run => run() });
  actions.create(); await entered; actions.create();
  for (let i = 0; i < 20; i++) await Promise.resolve();
  expect(firstSignal?.aborted).toBe(true);
  expect(calls).toBe(1); expect(writes).toBe(0); expect(active).toBe(1);
  release(); await second; actions.retire();
  expect(calls).toBe(2); expect(writes).toBe(0); expect(peak).toBe(1);
});


test("library risk probe remains pending after cancellation until the in-flight store finishes", async () => {
  let release!: () => void, started!: () => void;
  const held = new Promise<void>(resolve => { release = resolve; });
  const entered = new Promise<void>(resolve => { started = resolve; });
  let stored = false, active = 0, peak = 0, settled = false;
  const gate = new SupersedeGateV1(), controller = new AbortController();
  gate.connect({ capture: () => librarySupersedeTargetV1({ alive: () => true, stored: () => stored, store: async () => { active++; peak = Math.max(peak, active); started(); await held; stored = true; active--; }, wait: async () => {}, saveFile: async () => false }) });
  const first = supersededForNewDocumentV1(gate, () => 7, 7, controller.signal).then(result => { settled = true; return result; });
  await entered; controller.abort();
  for (let i = 0; i < 20; i++) await Promise.resolve();
  expect(settled).toBe(false); expect(active).toBe(1);
  release(); expect(await first).toBe(false); expect(peak).toBe(1);
});
