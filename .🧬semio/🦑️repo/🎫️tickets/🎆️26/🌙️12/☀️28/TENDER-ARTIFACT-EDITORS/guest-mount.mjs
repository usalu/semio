import { readFileSync } from "node:fs";
import { stripTypeScriptTypes } from "node:module";
import { dirname, isAbsolute, resolve } from "node:path";
import { rollup } from "rollup";
import Ajv from "ajv";
import tenderSchema from "../../../../../../../✏️s/🔌️plugins/📑️tender/🗿️artifacts/tendering/schema.json" with { type: "json" };
import { fileURLToPath } from "node:url";
import fixture from "./guest-mount.json" with { type: "json" };
import { originalOperationWorkerSource } from "../../../../../../../🧰️framework/🔨️modules/🎭️actor/🎟️retained-turn/🟦️.ts";
import { PLUGIN_HOST_IMPORT } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization/🧾️contract/🟦️.ts";
import { pluginStagedGuestSource } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🎚️staged-guest/🟦️.ts";

/** 🎬️ Bundles the framework's UI and scene decoders for both probe hosts. */
export async function guestCodecsSource(name, sourceText) {
  const entry = "tender:guest-codecs";
  const bundle = await rollup({
    input: entry,
    treeshake: { moduleSideEffects: false },
    onwarn(warning, report) {
      if (warning.code !== "UNRESOLVED_IMPORT") report(warning);
    },
    plugins: [{
      name: "tender-mount-codecs",
      resolveId(id, importer) {
        if (id === entry) return id;
        if (isAbsolute(id)) return id;
        if (importer && id.startsWith(".")) return resolve(dirname(importer), id);
      },
      load(id) {
        if (id === entry) return sourceText;
        if (id.endsWith(".json")) return "export default " + readFileSync(id, "utf8");
        if (id.endsWith(".ts")) return stripTypeScriptTypes(readFileSync(id, "utf8"), { mode: "transform" });
      }
    }]
  });
  const { output: [chunk] } = await bundle.generate({ format: "iife", name, inlineDynamicImports: true });
  await bundle.close();
  if (chunk.imports.length) throw Error("Tender UI decoder bundle requires external modules: " + chunk.imports.join(", "));
  return chunk.code;
}

const editorProfiles = [
  { appId: fixture.open.appId, currency: fixture.source.currency },
  { appId: "s.tender.gaeb@1/*#editor", currency: "EUR" },
  { appId: "s.tender.onorm@1/*#editor", currency: "EUR" },
  { appId: "s.tender.sia@1/*#editor", currency: "CHF" }
];

/** 🪟️ Exercises a fresh editor guest using the same Stage and Original Source drivers as the browser actor. */
export async function mountProbe() {
  const ajv = new Ajv({ strict: false });
  if (!ajv.validate(tenderSchema, fixture.source)) throw Error(ajv.errorsText());
  const framework = new URL("../../../../../../../🧰️framework/🔨️modules/", import.meta.url);
  const statement = (names, path) => "export { " + names + " } from " + JSON.stringify(fileURLToPath(new URL(path, framework))) + ";";
  const codecs = await guestCodecsSource("mountCodecs", [
    statement("decodePackValue, decodeScenePackValue", "🎁️packs/🟦️.ts"),
    statement("decodeAppFrame", "🧾️app-channel/🎞️frame-codec/🟦️.ts"),
    statement("faultDisplayMessage", "🧾️app-channel/📋️report-decoders/🟦️.ts"),
    statement("shellFrameBytes", "🎭️actor/🖼️wire-turn/🔖️turn-result/🟦️.ts")
  ].join("\n"));
  return `
{
${codecs}
${originalOperationWorkerSource()}
${pluginStagedGuestSource()}
const fixture = ${JSON.stringify(fixture)};
const editorProfiles = ${JSON.stringify(editorProfiles)};
const clock = () => actorHost.operationClockUs();
const host = createActorHost(fixture.open.actor, BigInt(fixture.open.activationGeneration));
host.__bindOriginalClock(clock);
const guest = pluginStagedGuest(await factory.instantiate(compileCore, {
  ...factory.wasiImports,
  ${JSON.stringify(PLUGIN_HOST_IMPORT)}: host
}));
const reactor = Object.fromEntries(["admitActorContext", "admitActorInput", "poll"].map(name => [
  name, async (...args) => {
    const budget = args.at(-1);
    host.__checkoutOriginal(budget);
    try { return await guest.reactor[name](...args); }
    finally { host.__returnOriginal(budget); }
  }
]));
const turns = new OriginalSelfIssuedTurns({ ...guest, reactor }, clock);
const decoder = new TextDecoder();
const stringify = value => JSON.stringify(value, (_key, item) => typeof item === "bigint" ? item.toString() : item);
async function poll(instance, event) {
  try {
    const result = await turns.poll(event ? [event] : [], fixture.shape);
    if (result.status.tag === "faulted") throw Error(decoder.decode(result.status.val));
    for (const effect of result.effects) {
      const bytes = mountCodecs.shellFrameBytes(effect, instance);
      const frame = bytes && mountCodecs.decodeAppFrame(bytes);
      if (frame?.Error) throw Error(mountCodecs.faultDisplayMessage(frame.Error.fault, mountCodecs.decodePackValue));
    }
    return result;
  } catch (error) {
    throw Error("Tender guest " + (event?.tag ?? "continuation") + ": " +
      (host.__takeActorFault() ?? stringify(error.payload ?? error.originalCall ?? error.message)), { cause: error });
  }
}
async function until(instance, event, match, phase) {
  let result = await poll(instance, event);
  for (let count = 0; count < 4096; count++) {
    if (match(result)) return result;
    result = await poll(instance);
  }
  throw Error("Tender guest did not " + phase + " (" + stringify(result.status) + ")");
}
async function exerciseEditor(instance, profile) {
  const opened = await until(instance, { tag: "instance-open", val: {
    ...fixture.open,
    instance,
    appId: profile.appId,
    config: actorInputWire.encode({}),
    quotas: actorInputWire.encode({})
  }}, result => result.lifecycleReceipt?.tag === "captured", "capture " + profile.appId);
  const receipt = opened.lifecycleReceipt;
  if (receipt.val.lifetime.instanceId !== instance ||
      receipt.val.lifetime.activationGeneration !== BigInt(fixture.open.activationGeneration) ||
      receipt.val.requestSequence !== BigInt(fixture.open.requestSequence)) {
    throw Error("Unexpected Tender editor lifecycle receipt: " + stringify(receipt));
  }
  await poll(instance, { tag: "instance-lifecycle-ack", val: receipt });
  const nodeId = value => String(value?.value ?? value);
  const viewState = {
    ...fixture.viewState,
    windowInstances: Object.values(fixture.windows).map(window => ({ id: window.id, windowKindId: window.bodyKey }))
  };
  async function mount(window) {
    const surface = { instance, surface: window.id };
    const view = { ...viewState, windowId: window.id, activeWindowKindId: window.bodyKey };
    const nodes = [];
    let result = await poll(instance, {
      tag: "surface-visible",
      val: { surface, bodyKey: window.bodyKey, viewState: actorInputWire.encode(view) }
    });
    for (let count = 0; count < 4096; count++) {
      const patch = result.uiPatches.find(patch => patch.surface.instance === surface.instance && patch.surface.surface === surface.surface);
      if (!patch) {
        result = await poll(instance);
        continue;
      }
      if (result.uiPatchReceipt?.lifetime.guestLifetime !== receipt.val.lifetime.guestLifetime) throw Error("Tender patch lifetime mismatch");
      nodes.push(...patch.ops.filter(op => op.tag === "upsert").map(op => mountCodecs.decodePackValue(op.val.node)));
      result = await poll(instance, { tag: "patch-ack", val: { receipt: result.uiPatchReceipt, surface, revision: patch.revision } });
      if (patch.ops.some(op => op.tag === "set-root")) return nodes;
    }
    throw Error("Tender guest did not render " + window.id + " (" + stringify(result.status) + ")");
  }
  function textEditor(nodes) {
    const editor = nodes.find(node => node.component?.docSchema === "text-editor@1");
    if (!editor) throw Error("Tender UI patch has no text editor: " + nodes.map(node => node.key).join(", "));
    const scene = mountCodecs.decodeScenePackValue(Uint8Array.from(editor.component.doc.bytes, item => Number(item?.value ?? item)));
    const nodeById = new Map(nodes.map(node => [nodeId(node.id), node]));
    const carrier = nodes.find(node => node.key === "framework.scene.text.buffer");
    const buffer = nodeById.get(nodeId(carrier?.children?.[0]))?.component?.value;
    return { settings: JSON.parse(scene.settingsJson), buffer };
  }
  const { settings, buffer } = textEditor(await mount(fixture.windows.source));
  for (const [key, expected] of Object.entries(fixture.controls)) {
    if (settings[key] !== expected) throw Error("Tender editor control " + key + ": " + stringify(settings[key]));
  }
  const expectedBill = { ...fixture.source, currency: profile.currency };
  const bill = typeof buffer === "string" ? JSON.parse(buffer) : null;
  if (!bill || Object.keys(bill).length !== Object.keys(expectedBill).length ||
      !Object.entries(expectedBill).every(([key, value]) => stringify(bill[key]) === stringify(value))) {
    throw Error("Tender editor returned an unexpected source: " + stringify(buffer));
  }
  const positionNodes = await mount(fixture.windows.positions);
  const table = positionNodes.find(node => node.component?.type === "table")?.component;
  if (table?.label !== fixture.windows.positions.label ||
      !fixture.windows.positions.columnPrefix.every((label, index) => table.columns?.[index] === label) ||
      positionNodes.some(node => node.component?.type === "tableRow")) {
    throw Error("Unexpected empty Tender Positions table: " + stringify(table));
  }
  const preview = textEditor(await mount(fixture.windows.preview));
  if (preview.settings.readOnly !== true || preview.buffer !== fixture.windows.preview.text.replaceAll(fixture.source.currency, profile.currency)) {
    throw Error("Unexpected Tender Preview: " + stringify(preview));
  }
  console.error("Guest " + profile.appId + " Source, Positions and Preview mounted (" + profile.currency + ")");
}
for (const [index, profile] of editorProfiles.entries()) {
  await exerciseEditor(fixture.open.instance + index, profile);
}

}
`;
}
