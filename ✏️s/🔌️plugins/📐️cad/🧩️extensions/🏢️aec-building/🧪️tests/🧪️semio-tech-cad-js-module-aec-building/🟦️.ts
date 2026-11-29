import type { AecBuildingTestDependencies } from "../../🎒️test-dependencies/🟦️.ts";
import * as vitestRuntime from "vitest";
import { AEC_BUILDING_MODEL_DEFINITION_ID } from "../../🟦️.ts";
import { core } from "@semio-tech/cad-js";
import { spatialKernelCommandFor } from "@semio-tech/s-spatial-kernel-ts/spatial";
import { readdirSync, readFileSync } from "node:fs";

type TestSource = { readonly url: string };

export async function registerTests1(vitest: NonNullable<ImportMeta["vitest"]>, dependencies: AecBuildingTestDependencies, source: TestSource): Promise<void> {
  const { AEC_BUILDING_MODEL_DEFINITION_ID, typologyFromStepLayer } = dependencies;

  const { describe, expect, it } = vitest;
  const runtime = await import("@semio-tech/cad-cad-ts/standards/1/subsets/any/editor/engine/runtime");

  runtime.bootstrapCadModules();

  describe("@semio-tech/cad-js-module-aec-building", () => {
    it("maps STEP layer names to building typologies", () => {
      expect(typologyFromStepLayer("Beams", AEC_BUILDING_MODEL_DEFINITION_ID)).toBe("building.building.beam");
      expect(typologyFromStepLayer("Column", AEC_BUILDING_MODEL_DEFINITION_ID)).toBe("building.building.column");
    });

    it("registers a kernel command for every From2PointsAndHeight action the model definition declares, beams and railings included", () => {
      const modelDefinition = new URL("../../../../🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/📚️examples/🖼️assets/🏗️modelDefinitions/🏢️aec.building/", import.meta.url);
      const declared = readdirSync(new URL("🎬️actions/", modelDefinition)).filter((name) => name.endsWith("From2PointsAndHeight.json")).map((name) => (JSON.parse(readFileSync(new URL(`🎬️actions/${name}`, modelDefinition), "utf8")) as { id: string }).id);
      expect(declared).toEqual(expect.arrayContaining(["building.building.placeBeamFrom2PointsAndHeight", "building.building.placeRailingFrom2PointsAndHeight"]));
      for (const id of declared) expect(spatialKernelCommandFor(id), id).not.toBeNull();
      for (const typology of ["🪵️Beam", "🚧️Railing"]) {
        const actions = (JSON.parse(readFileSync(new URL(`🗂️typologies/${typology}/🔣️typology.json`, modelDefinition), "utf8")) as { actions: string[] }).actions;
        expect(actions.some((action) => declared.includes(action)), typology).toBe(true);
      }
    });
  });

}

const dependencies: AecBuildingTestDependencies = { AEC_BUILDING_MODEL_DEFINITION_ID, typologyFromStepLayer: core.typologyFromStepLayer };
await registerTests1(vitestRuntime, dependencies, { url: new URL("../../🟦️.ts", import.meta.url).href });
