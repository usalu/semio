/** 📜️ The data-only action documents, typology kits and interpolate curve rollback tests. */
import { localizedLabel, parseLocalizedLabel } from "@semio-tech/s-spatial-kernel-ts/geometry/localized-label";
import { listModelDefinitionStatDefinitions } from "@semio-tech/s-spatial-kernel-ts/geometry/stats";
import { listModelDefinitionTransformations } from "@semio-tech/s-spatial-kernel-ts/geometry/transformation-spec";
import { listModelDefinitionAttributeDefinitions, listModelDefinitionPropertyDefinitions, listModelDefinitionTypologies } from "@semio-tech/s-spatial-kernel-ts/geometry/typology";
import { isShapeModelDefinition, listModelDefinitionManifests, presentedModelDefinitionIds } from "@semio-tech/s-spatial-kernel-ts/geometry/definition-catalog";
import { listTypologiesForModelDefinition, modelDefinitionIdForInteraction, validateAttributeValue } from "@semio-tech/s-spatial-kernel-ts/geometry/definition-ownership";
import { listConstructableTypologiesForModelDefinition, typologyConstructInteractionId, typologyHasNativeConstructKit } from "../../../../../🧬️typology/🟦️.ts";
import { listModelDefinitionActionSpecs, parseActionSpec } from "../../../../../🎬️actions/🧬️action-contract/🟦️.ts";
import type { SpatialKernel, SpatialPreviewKernel } from "@semio-tech/s-spatial-kernel-ts/spatial";
import type { RegistriesTestKit } from "../🧰️kit/🟦️.ts";
import { UNBUILT_ACTIONS } from "../../../../../🎬️actions/🏃️action-execution/🟦️.ts";
import { isBlendAction } from "../../../../🏃️interaction-runtime/🎨️blend/🟦️.ts";
import { isConstructAction } from "../../../../🏃️interaction-runtime/🏗️construct/🟦️.ts";
import { isEditAction } from "../../../../🏃️interaction-runtime/🔀️edits/🟦️.ts";
import attributeValues from "../../../../../../../../../../../🏷️attribute-spec/🧪️tests/🧫️fixtures/🔣️.json";

/** 🧱 Registers the executable field rejection, model-definition action loading, typology construct kits and the interpolate curve rollback tests. */
export function registerActionDocumentAndTypologyKitTests(kit: RegistriesTestKit): void {
  const { BrepjsKernel, M, Model, createInteractionRuntime, defaultModelDefinitionId, expect, it, listInteractionSpecs, loadSpatialInteraction, modelDefinitionActionRegistry, modelDefinitionInteractionRegistry, runRegisteredAction } = kit;
  it("rejects executable action document fields", () => {
    const base = {
      schema: "spatial.action",
      id: "x",
      version: "1.0.0",
      steps: [{ operation: "return", data: { kind: "const", value: 1 } }],
    };
    expect(parseActionSpec({ ...base, run: "x" })).toBeNull();
    expect(parseActionSpec({ ...base, code: "x" })).toBeNull();
    expect(parseActionSpec({ ...base, function: "x" })).toBeNull();
    expect(parseActionSpec({ ...base, steps: [{ operation: "eval", code: "x" }] })).toBeNull();
  });
  it("loads model-definition actions from data-only JSON specs", () => {
    const specs = listModelDefinitionActionSpecs();
    const registry = modelDefinitionActionRegistry();
    expect(specs.length).toBeGreaterThan(0);
    expect(specs.every((s) => registry.get(s.id)?.spec?.schema === "spatial.action")).toBe(true);
    expect(specs.every((s) => registry.get(s.id) !== null)).toBe(true);
    expect(registry.get("command.finish")?.spec?.schema).toBe("spatial.action");
    expect(registry.get("selection.selectAll")?.spec?.steps.some((s) => s.operation === "kernel.call" && s.function === "spatial.selection.apply")).toBe(true);
    expect(registry.get("command.addPoint")?.spec?.steps.some((s) => s.operation === "kernel.call" && s.function === "spatial.action.capability")).toBe(true);
    const allowedKernelFunctions = new Set(["spatial.selection.apply", "spatial.action.capability"]);
    expect(specs.every((spec) => spec.steps.every((step) => step.operation !== "kernel.call" || allowedKernelFunctions.has(step.function)))).toBe(true);
  });
  it("every shipped label and description carries English and German and rejects a plain string", () => {
    expect(parseLocalizedLabel("Box")).toBeNull();
    expect(parseLocalizedLabel({ native: { en: "Box" }, reuse: { en: "Box", de: "Quader" } })).toBeNull();
    expect(parseLocalizedLabel({ native: { en: "Box", de: " " }, reuse: { en: "Box", de: "Quader" } })).toBeNull();
    const texts: [string, ReturnType<typeof localizedLabel> | undefined][] = [
      ...listModelDefinitionManifests().flatMap((row) => [[`${row.id}.label`, row.label], [`${row.id}.description`, row.description]] as [string, ReturnType<typeof localizedLabel> | undefined][]),
      ...listModelDefinitionTypologies().flatMap((row) => [[`${row.id}.label`, row.label], [`${row.id}.description`, row.description]] as [string, ReturnType<typeof localizedLabel> | undefined][]),
      ...listModelDefinitionActionSpecs().map((row) => [`${row.id}.label`, row.label] as [string, ReturnType<typeof localizedLabel> | undefined]),
      ...listModelDefinitionAttributeDefinitions().flatMap((row) => [[`${row.id}.label`, row.label], [`${row.id}.description`, row.description]] as [string, ReturnType<typeof localizedLabel> | undefined][]),
      ...listModelDefinitionPropertyDefinitions().flatMap((row) => [[`${row.id}.label`, row.label], [`${row.id}.description`, row.description]] as [string, ReturnType<typeof localizedLabel> | undefined][]),
      ...listModelDefinitionStatDefinitions().flatMap((row) => [[`${row.id}.label`, row.label], [`${row.id}.description`, row.description], ...row.outputs.map((output) => [`${row.id}.${output.key}`, output.label] as [string, ReturnType<typeof localizedLabel> | undefined])] as [string, ReturnType<typeof localizedLabel> | undefined][]),
      ...listModelDefinitionTransformations().flatMap((row) => [[`${row.id}.label`, row.label], [`${row.id}.description`, row.description]] as [string, ReturnType<typeof localizedLabel> | undefined][]),
    ];
    expect(texts.length).toBeGreaterThanOrEqual(250);
    for (const [where, label] of texts) {
      if (label === undefined) continue;
      expect(label.native.en.trim(), where).not.toBe("");
      expect(label.native.de.trim(), where).not.toBe("");
      expect(label.reuse.en.trim(), where).not.toBe("");
      expect(label.reuse.de.trim(), where).not.toBe("");
    }
  });
  it("accepts exactly the attribute values its definition allows", () => {
    const base = listModelDefinitionAttributeDefinitions()[0]!;
    for (const { spec, value, valid } of attributeValues.cases) {
      expect(validateAttributeValue({ ...base, value: spec }, value), `${JSON.stringify(spec)} ${JSON.stringify(value)}`).toBe(valid);
    }
  });
  it("typology actions reference shipped declarative action specs", () => {
    const actionIds = new Set(listModelDefinitionActionSpecs().map((row) => row.id));
    for (const typology of listModelDefinitionTypologies()) {
      for (const actionId of typology.actions) {
        expect(actionIds.has(actionId), `${typology.id} → ${actionId}`).toBe(true);
      }
    }
  });
  it("builds or explicitly refuses the commit of every shipped interaction", () => {
    const registry = modelDefinitionActionRegistry();
    for (const { id } of listInteractionSpecs(modelDefinitionInteractionRegistry())) {
      const action = loadSpatialInteraction(id)!.commit.operation.action;
      expect(registry.has(action) || isConstructAction(action) || isBlendAction(action) || isEditAction(action), `${id} → ${action}`).toBe(true);
    }
    for (const action of Object.keys(UNBUILT_ACTIONS)) expect(registry.has(action), action).toBe(true);
  });
  it("every typology ships a construct kit or native placement interactions", () => {
    const interactionIds = new Set(listInteractionSpecs(modelDefinitionInteractionRegistry()).map((row) => row.id));
    for (const typology of listModelDefinitionTypologies()) {
      if (typology.id.includes(".kernel.")) continue;
      const construct = typologyConstructInteractionId(typology.id, typology.label);
      if (!typology.interactions.includes(construct)) {
        expect(typology.interactions.length, typology.id).toBeGreaterThan(0);
        for (const id of typology.interactions) expect(interactionIds.has(id), `${typology.id} → ${id}`).toBe(true);
        continue;
      }
      expect(typologyHasNativeConstructKit(typology)).toBe(true);
      expect(interactionIds.has(construct)).toBe(true);
      expect(loadSpatialInteraction(construct)?.commit.operation.action).toMatch(/^construct\.(parts|hosted)$/);
    }
  });
  it("every model-definition typology is constructable with native assets in its folder", () => {
    for (const manifest of listModelDefinitionManifests()) {
      const mdId = manifest.id;
      if (isShapeModelDefinition(mdId)) continue;
      for (const typology of listTypologiesForModelDefinition(mdId)) {
        if (!typologyHasNativeConstructKit(typology)) continue;
        const construct = typologyConstructInteractionId(typology.id, typology.label);
        expect(presentedModelDefinitionIds(mdId), `${mdId} → ${construct}`).toContain(modelDefinitionIdForInteraction(construct));
      }
      expect(listConstructableTypologiesForModelDefinition(mdId).length).toBe(listTypologiesForModelDefinition(mdId).filter(typologyHasNativeConstructKit).length);
    }
  });
  it("curve.interpolateCurve rolls back from committed when kernel returns empty commit diff", async () => {
    const spec = loadSpatialInteraction("curve.interpolateCurve")!;
    const model = new Model();
    const kernel = {
      executeCommandDiff: async () => ({ diff: {} }),
    } as unknown as SpatialKernel;
    const rt = createInteractionRuntime(spec, {
      kernel,
      previewKernel: Object.assign(Object.create(M), { nurbsCurveFromPoles: () => null }) as SpatialPreviewKernel,
      mode: "fast",
      document: { model, nodes: [] },
      activeModelDefinitionId: defaultModelDefinitionId(),
    });
    await rt.send({ kind: "pointer.down", point: [0, 0, 0], modifiers: {} });
    await rt.send({ kind: "pointer.down", point: [2, 1, 0], modifiers: {} });
    await rt.send({ kind: "confirm", modifiers: {} });
    expect(rt.getSnapshot().state).toBe("next_point");
    expect(rt.getSnapshot().lastResponse?.ok).toBe(false);
    expect(rt.getSnapshot().lastResponse?.errors?.[0]?.code, JSON.stringify(rt.getSnapshot().lastResponse?.errors)).toBe("interaction.emptyCommit");
  });
}
