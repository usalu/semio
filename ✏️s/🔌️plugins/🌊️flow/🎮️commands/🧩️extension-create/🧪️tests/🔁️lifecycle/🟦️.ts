/** 🔁️ A generated extension from creation to removal: the command writes it, its manifest is the one the registry's shared
 * lifecycle cases install, and those cases drive the extension store, the availability stream, the ledger, the contributions
 * push and what a canvas reads of the manifest. The registry itself runs the same cases in `📔️registry/🧪️tests/🧮️composition`.
 * @see ../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/📔️registry/🧪️tests/🧫️fixtures/🔣️lifecycle.json */
import Ajv from "ajv";
import { expect, test } from "bun:test";
import { existsSync, mkdtempSync, readFileSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { createExtensionSource, createMemoryStoragePort, extensionSourceEventToPluginSourceEvent, scopeContributionsJson } from "../../../../../../../🧰️framework/📦️packages/🟦️typescript/🟦️.ts";
import schema from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🧩️extensions/🧬️schema/🔣️.json";
import lifecycle from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/📔️registry/🧪️tests/🧫️fixtures/🔣️lifecycle.json";
import { createContributionsPublisher } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🧩️contributions/🟦️.ts";
import { commitExtensionLedgerEventV1, contributingProgramsV1, contributionsGenerationV1, extensionDependencyRefusalsV1, extensionRefusalTextsV1, pluginSourceActionsV1, readExtensionLedgerV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🧩️extension-lifecycle/🟦️.ts";
import { catalogueDisplays, displayContent, displayFor } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🕸️NodeGraph/📺️displays/🟦️.ts";
import { catalogueProblems, localizeCatalogueSections } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🕸️NodeGraph/🧩️extension-texts/🟦️.ts";
import { catalogueConversions, portValueTypesConnectable } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🕸️NodeGraph/🧰️graph-core/🟦️.ts";
import { templateOperation, templateSection } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🕸️NodeGraph/📋️templates/🟦️.ts";
import { wireDropSections } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🕸️NodeGraph/🪢️wire-drop/🟦️.ts";
import { SHELL_TERMINOLOGIES } from "../../../../../../../🧰️framework/🔨️modules/🛂️manifest/🏷️localized-labels/🟦️.ts";
import { createExtensionStore, packExtensionPackage } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🏪️store/📥️installation/🟦️.ts";
import { createFlowExtensionV1, parseFlowExtensionRequestV1 } from "../../🟦️.ts";

const manifests = lifecycle.manifests as unknown as Record<string, { version: string; contributes: Record<string, any> }>;
const PLUGIN_ID = "flow-extension-sample";
const EXTENSIONS = new Set<string>();

test("the generated extension declares the manifest the registry's lifecycle cases install, and its own checks pass", async () => {
  const scratch = mkdtempSync(join(tmpdir(), "flow-extension-lifecycle-"));
  try {
    const directory = await createFlowExtensionV1(parseFlowExtensionRequestV1(["sample", "--en", "Sample", "--de", "Beispiel"]), { repoRoot: scratch });
    const read = (path: string) => JSON.parse(readFileSync(join(scratch, directory, path), "utf8"));
    const manifest = read("🧪️tests/🧫️fixtures/📇️manifest/🔣️.json");
    expect(manifest).toEqual(manifests.v1);
    expect(read("🌐️translations/🔣️.json")).toEqual(manifest.contributes.translations);
    expect(new Ajv({ strict: false }).compile(schema)(manifest)).toBe(true);
    for (const member of ["schemas", "operators", "conversions", "controls", "displays", "templates"]) expect(manifest.contributes[member].length, member).toBeGreaterThan(0);
    expect(new Set(manifest.contributes.operators.flatMap((operator: { group: string[] }) => operator.group)).size).toBeGreaterThan(1);
    const checks = Bun.spawnSync([process.execPath, "test", "./🧪️tests/🟦️.ts"], { cwd: join(scratch, directory) });
    expect(checks.exitCode, checks.stderr.toString()).toBe(0);
  } finally {
    rmSync(scratch, { recursive: true, force: true });
  }
});

test("the store installs, updates and removes it, keeps the installed one when an update is broken, and the stream names its module", async () => {
  const root = mkdtempSync(join(tmpdir(), "flow-extension-store-"));
  try {
    const store = createExtensionStore({ installRoot: root, repoRoot: root, materializer: async (input) => ({ moduleUrl: `/installed/${input.directoryName}/${input.version}.js` }) });
    const label = Object.fromEntries(SHELL_TERMINOLOGIES.map((terminology) => [terminology, { en: "Sample", de: "Beispiel" }])) as never;
    const pack = (version: string, wasm: Uint8Array) => packExtensionPackage({ manifest: { extensionId: PLUGIN_ID, directoryName: "🧩️flow-extension-sample", label, version, extends: "flow", capabilities: [], contributions: [], packageFormat: 1 }, descriptor: { manifest: { pluginId: PLUGIN_ID, version } }, componentWasm: wasm });
    const wasm = new Uint8Array([0, 97, 115, 109, 1, 0, 0, 0]);
    const installed = await store.installFromBytes(pack("0.1.0", wasm));
    await expect(store.installFromBytes(pack("0.2.0", new Uint8Array([1, 2, 3, 4])))).rejects.toThrow(/WebAssembly/);
    await expect(store.installFromBytes(pack("next", wasm))).rejects.toThrow(/version number/);
    const failing = createExtensionStore({ installRoot: root, repoRoot: root, materializer: async () => { throw new Error("transpile failed"); } });
    await expect(failing.installFromBytes(pack("0.3.0", wasm))).rejects.toThrow(/transpile failed/);
    expect(await store.listInstalled()).toEqual([installed]);
    const served = () => JSON.parse(readFileSync(join(root, "🧩️flow-extension-sample", "🔣️.json"), "utf8")).manifest as { pluginId: string; version: string };
    expect(served()).toEqual({ pluginId: PLUGIN_ID, version: "0.1.0" });
    const updated = await store.installFromBytes(pack("0.2.0", wasm));
    expect((await store.listInstalled()).map((row) => row.version)).toEqual(["0.2.0"]);
    expect(served().version).toBe("0.2.0");

    let listener: (event: unknown) => void = () => {};
    const source = createExtensionSource({ extensions: [], extensionModuleUrl: () => "" } as never, (next) => { listener = next; return () => {}; });
    const announced: unknown[] = [];
    source.subscribe((event) => announced.push(event));
    listener({ kind: "snapshot", extensions: [installed] });
    listener({ kind: "installed", extensionId: PLUGIN_ID, installedAt: updated.installedAt, moduleUrl: updated.moduleUrl });
    expect((await source.list()).map((entry) => entry.pluginId)).toEqual([PLUGIN_ID]);
    expect((await source.acquireModule(PLUGIN_ID, updated.installedAt, { signal: new AbortController().signal })).moduleUrl).toBe(`${updated.moduleUrl}?v=${updated.installedAt}`);
    expect(announced.map((event) => pluginSourceActionsV1(event as never, new Set()).load.map((row) => row.pluginId))).toEqual([[PLUGIN_ID], [PLUGIN_ID]]);

    await store.uninstall(PLUGIN_ID);
    expect(existsSync(join(root, "🧩️flow-extension-sample"))).toBe(false);
    listener({ kind: "uninstalled", extensionId: PLUGIN_ID });
    expect(pluginSourceActionsV1(announced.at(-1) as never, new Set())).toEqual({ load: [], remove: [PLUGIN_ID] });
    expect(await source.list()).toEqual([]);
    expect(extensionSourceEventToPluginSourceEvent({ kind: "uninstalled", extensionId: PLUGIN_ID })).toEqual({ kind: "removed", pluginId: PLUGIN_ID });
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
});

/** 📦️ The loaded programs of one lifecycle step: Flow and every installed extension with its manifest. */
function programs(installed: readonly { pluginId: string; manifest: string }[], cache: Map<string, object>) {
  return [{ pluginId: "flow", manifest: cache.get("flow") as never }, ...installed.map((row) => {
    const key = `${row.pluginId}:${row.manifest}`;
    const manifest = cache.get(key) ?? { version: "0.1.0", dependencies: [{ pluginId: "flow", version: "=0.1.0" }], topicContributions: [{ topic: "flow.extension", payload: { manifestJson: JSON.stringify(manifests[row.manifest]) } }] };
    cache.set(key, manifest);
    return { pluginId: row.pluginId, manifest: manifest as never };
  })];
}

test("every lifecycle step pushes exactly the enabled contributions, and the disabled choice is remembered", async () => {
  const storage = createMemoryStoragePort();
  const cache = new Map<string, object>([["flow", { version: "0.1.0" }]]);
  const pushed: string[] = [];
  type Environment = { loaded: ReturnType<typeof programs>; disabled: ReadonlySet<string> };
  const publisher = createContributionsPublisher<Environment>({
    registryGeneration: (environment) => contributionsGenerationV1(environment.loaded, environment.disabled),
    buildPack: (_session, environment) => scopeContributionsJson(contributingProgramsV1(environment.loaded, environment.disabled) as never, "flow", ["flow.extension"]),
    install: async (_session, json) => void pushed.push(json),
  });
  for (const step of lifecycle.steps) {
    for (const row of step.installed) EXTENSIONS.add(row.pluginId);
    for (const pluginId of EXTENSIONS) commitExtensionLedgerEventV1(storage, { event: "enabledSet", extensionId: pluginId, enabled: !(step.disabled as readonly string[]).includes(pluginId), extendsHost: "flow" });
    const disabled = new Set(readExtensionLedgerV1(storage).filter((entry) => !entry.enabled).map((entry) => entry.extensionId));
    expect([...disabled], step.id).toEqual(step.disabled);
    const outcome = await publisher.publish({ pluginId: "flow", instanceId: 1 }, { loaded: programs(step.installed, cache), disabled });
    expect(outcome.status, step.id).toBe("installed");
    const sent = (JSON.parse(pushed.at(-1)!) as { pluginId: string; topicContribution: { payload: { manifestJson: string } } }[]).map((entry) => [entry.pluginId, JSON.parse(entry.topicContribution.payload.manifestJson)]);
    expect(sent, step.id).toEqual(step.installed.filter((row) => !disabled.has(row.pluginId)).map((row) => [row.pluginId, manifests[row.manifest]]));
  }
});

test("an extension built for another Flow version is refused in both languages and contributes nothing", () => {
  const loaded = [{ pluginId: "flow", manifest: { version: "0.1.0" } }, { pluginId: PLUGIN_ID, manifest: { version: "0.1.0", dependencies: [{ pluginId: "flow", version: "=9.0.0" }], topicContributions: [{ topic: "flow.extension" }] } }];
  expect(contributingProgramsV1(loaded, new Set()).map((entry) => entry.pluginId)).toEqual(["flow"]);
  for (const language of ["en", "de"] as const) expect(extensionRefusalTextsV1(extensionDependencyRefusalsV1(loaded), language)[0]).toContain("=9.0.0");
  expect(extensionRefusalTextsV1(extensionDependencyRefusalsV1(loaded), "en")).not.toEqual(extensionRefusalTextsV1(extensionDependencyRefusalsV1(loaded), "de"));
});

test("a canvas reads every contribution of the manifest in English and German", () => {
  const { contributes } = manifests.v1!;
  const catalogue = {
    extensions: [{ id: "sample", name: "Sample", translations: contributes.translations, conversions: contributes.conversions, controls: contributes.controls, displays: contributes.displays, templates: contributes.templates.map((row: { id: string; tree: unknown }) => ({ id: row.id, treeJson: JSON.stringify(row.tree) })) }],
    diagnostics: [{ extensionId: "sample", code: "invalidVersion", member: "version", subject: "next", message: { en: "bad version", de: "falsche Version" } }],
  } as never;
  const sections = [{ id: "sample/Numbers", title: "Sample / Numbers", items: [{ kind: "neuron", neuronKind: "sample.double", name: "Double", abbreviation: "Dbl", icon: "", summary: "" }] }] as never;
  expect([localizeCatalogueSections(sections, catalogue, "en")[0]!.items![0]!.name, localizeCatalogueSections(sections, catalogue, "de")[0]!.items![0]!.name]).toEqual(["Double", "Verdoppeln"]);
  expect([templateSection(catalogue, "en", "Templates")!.items![0]!.name, templateSection(catalogue, "de", "Vorlagen")!.items![0]!.name]).toEqual(["Quadruple", "Vervierfachen"]);
  expect(templateOperation(catalogue, "sample.quadruple", { x: 1, y: 2 })).toMatchObject({ operation: "paste", x: 1, y: 2 });
  expect(displayFor(catalogueDisplays(catalogue), "sample.double", "doubled", 4)!.kind).toBe("number");
  expect(displayFor(catalogueDisplays(catalogue), "sample.other", "other", { $schema: "sample.amount", value: 3 })!.kind).toBe("number");
  expect(displayContent("number", { $schema: "sample.amount", value: 3 })).toEqual({ kind: "text", text: "3" });
  expect(catalogueProblems(sections, catalogue, "de")).toEqual([{ sectionId: "sample/Numbers", title: "Sample", message: "falsche Version" }]);
  const conversions = catalogueConversions(catalogue);
  expect([portValueTypesConnectable(["number"], ["sample.amount"], conversions), portValueTypesConnectable(["sample.amount"], ["number"], conversions), portValueTypesConnectable(["text"], ["sample.amount"], conversions), portValueTypesConnectable(["number"], ["sample.amount"])]).toEqual([true, true, false, false]);
  const operators = contributes.operators.map((operator: { id: string; inputs: unknown[]; outputs: unknown[] }) => ({ id: operator.id, inputs: operator.inputs, outputs: operator.outputs }));
  const amounts = [{ id: "a", title: "A", items: operators.map((operator: { id: string }) => ({ kind: "neuron", neuronKind: operator.id, name: operator.id, abbreviation: "", icon: "", summary: "" })) }] as never;
  const offered = (known: readonly never[]) => wireDropSections(amounts, operators as never, { direction: "output", valueTypes: ["number"] }, known)[0]!.items!.map((item) => item.neuronKind);
  expect(offered([])).not.toContain("sample.label");
  expect(offered(conversions as never)).toContain("sample.label");
});
