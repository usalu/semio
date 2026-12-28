import type { RuntimeTestDependencies } from "../../🎒️test-dependencies/🟦️.ts";
import * as vitestRuntime from "vitest";
import { applyCadContributionsInstalledV1, bootstrapCadModules, CAD_EDITOR_RECEIVER_APP_ID, CAD_PLUGIN_ID, installCadContributionsReceiverV1 } from "../../🟦️.ts";
import { publishProgramContributionsInstalledV1 } from "@semio-tech/framework";
import { readFileSync } from "node:fs";

type TestSource = { readonly url: string };
const activationFixture = JSON.parse(readFileSync(new URL("../🧫️fixtures/🔌️activation-lifecycle.json", import.meta.url), "utf8")) as {
  readonly receiver: { readonly pluginId: string; readonly appId: string; readonly instances: readonly number[] };
  readonly enabled: unknown[];
  readonly spoofed: unknown[];
  readonly unknownInheritedId: unknown[];
  readonly disabled: unknown[];
  readonly rejectedReceivers: readonly { readonly pluginId: string; readonly appId: string }[];
  readonly expectedObjectCount: readonly number[];
};

export async function registerTests1(vitest: NonNullable<ImportMeta["vitest"]>, dependencies: RuntimeTestDependencies, source: TestSource): Promise<void> {
  const { bootstrapCadModules } = dependencies;

  const { describe, expect, it } = vitest;
  const { defaultModelDefinitionId, listModelDefinitionManifests } = await import("@semio-tech/s-spatial-kernel-ts/geometry/definition-catalog");
  const { Model } = await import("@semio-tech/s-spatial-kernel-ts/geometry/model");
  const { listTransformationsIntoModelDefinition } = await import("@semio-tech/s-spatial-kernel-ts/geometry/transformation-spec");
  const { loadPropertyDefinition } = await import("@semio-tech/s-spatial-kernel-ts/geometry/typology");
  const { loadStatDefinition } = await import("@semio-tech/s-spatial-kernel-ts/geometry/stats");
  const { resolveModelDefinitionScope } = await import("@semio-tech/s-spatial-kernel-ts/geometry/selection-operations");
  const { computeStat } = await import("@semio-tech/s-spatial-kernel-ts/geometry/stats");
  const { SPATIAL_SHAPE_VOLUME_PROPERTY_ID } = await import("@semio-tech/cad-js-module-spatial-shape");
  const { AEC_BUILDING_ENERGY_MODEL_DEFINITION_ID, ENERGY_DEMAND_STAT_ID } = await import("@semio-tech/cad-js-module-aec-building-energy");

  bootstrapCadModules("[]");

  describe("@semio-tech/cad-js/runtime", () => {
    it("loads model definition manifests and catalogs", () => {
      const manifests = listModelDefinitionManifests();
      expect(manifests.some((row) => row.id === defaultModelDefinitionId())).toBe(true);
      expect(manifests.some((row) => row.id === AEC_BUILDING_ENERGY_MODEL_DEFINITION_ID)).toBe(true);
      expect(loadPropertyDefinition(SPATIAL_SHAPE_VOLUME_PROPERTY_ID)?.unit).toBe("volume");
      expect(loadStatDefinition(ENERGY_DEMAND_STAT_ID)?.outputs.some((row) => row.key === "heatedVolume")).toBe(true);
      expect(listTransformationsIntoModelDefinition(AEC_BUILDING_ENERGY_MODEL_DEFINITION_ID).some((row) => row.id === "from_geometry")).toBe(true);
    });

    it("scopes catalogs to active model definition", () => {
      const shape = resolveModelDefinitionScope(defaultModelDefinitionId());
      const energy = resolveModelDefinitionScope(AEC_BUILDING_ENERGY_MODEL_DEFINITION_ID);
      expect(shape.interactions.some((row) => row.id === "primitive.box")).toBe(true);
      expect(energy.interactions.every((row) => row.id.startsWith("energy.energy.construct"))).toBe(true);
      expect(energy.typologies.some((row) => row.id === "energy.energy.hull")).toBe(true);
    });

    it("accepts the exact CAD editor receiver and rejects other plugin or app sessions", () => {
      for (const receiver of activationFixture.rejectedReceivers) expect(applyCadContributionsInstalledV1({ receiver: { ...receiver, instanceId: 7 }, json: "[]" })).toBe(false);
      expect(applyCadContributionsInstalledV1({ receiver: { ...activationFixture.receiver, instanceId: 7 }, json: JSON.stringify(activationFixture.disabled) })).toBe(true);
      expect(CAD_PLUGIN_ID).toBe(activationFixture.receiver.pluginId);
      expect(CAD_EDITOR_RECEIVER_APP_ID).toBe(activationFixture.receiver.appId);
    });

    it("activates, retains, and removes extension computers across CAD editor instances", async () => {
      const shape = JSON.stringify(activationFixture.enabled);
      const receiver = (instanceId: number) => ({ pluginId: activationFixture.receiver.pluginId, appId: activationFixture.receiver.appId, instanceId });
      const target = new EventTarget();
      installCadContributionsReceiverV1(target);
      const model = new Model();
      const object = { id: "shape-a", typology: "spatial.shape.primitive.box", primitives: {} } as Parameters<typeof computeStat>[1]["objects"][number];
      model.objects[object.id] = object;
      const defn = loadStatDefinition("spatial.shape.geometry")!;
      const kernel = { syncSolidsFromModel: async () => {} };
      const compute = () => computeStat(defn, { model, kernel: kernel as never, modelDefinitionId: "spatial.shape", scope: "model", objects: [object] });
      publishProgramContributionsInstalledV1(target, { receiver: receiver(7), json: JSON.stringify(activationFixture.spoofed) });
      expect((await compute()).objectCount).toBe(activationFixture.expectedObjectCount[2]);
      publishProgramContributionsInstalledV1(target, { receiver: receiver(7), json: JSON.stringify(activationFixture.unknownInheritedId) });
      expect((await compute()).objectCount).toBe(activationFixture.expectedObjectCount[2]);
      publishProgramContributionsInstalledV1(target, { receiver: receiver(7), json: shape });
      expect((await compute()).objectCount).toBe(activationFixture.expectedObjectCount[0]);
      publishProgramContributionsInstalledV1(target, { receiver: receiver(8), json: shape });
      publishProgramContributionsInstalledV1(target, { receiver: receiver(7), json: JSON.stringify(activationFixture.disabled) });
      expect((await compute()).objectCount).toBe(activationFixture.expectedObjectCount[1]);
      publishProgramContributionsInstalledV1(target, { receiver: receiver(8), json: JSON.stringify(activationFixture.disabled) });
      expect((await compute()).objectCount).toBe(activationFixture.expectedObjectCount[2]);
    });
  });

}

const dependencies: RuntimeTestDependencies = { bootstrapCadModules };
await registerTests1(vitestRuntime, dependencies, { url: new URL("../../🟦️.ts", import.meta.url).href });
