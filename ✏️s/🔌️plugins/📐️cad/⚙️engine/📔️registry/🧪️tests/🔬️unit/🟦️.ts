import { describe, expect, it } from "vitest";
import type { TypologyRef } from "@semio-tech/s-spatial-kernel-ts/geometry";
import { ImportProfileMissingError, registerImportProfile, typologyFromStepLayer } from "../../🟦️.ts";

const typology = (value: string) => value as TypologyRef;

describe("typologyFromStepLayer", () => {
  it("maps a layer through the registered profile, its plural and singular forms, and the fallback", () => {
    registerImportProfile("test.registry.profiled", { layerTypology: { beam: typology("t.beam"), walls: typology("t.wall") }, fallbackTypology: typology("t.other") });
    expect(typologyFromStepLayer("Beam", "test.registry.profiled")).toBe("t.beam");
    expect(typologyFromStepLayer("Beams", "test.registry.profiled")).toBe("t.beam");
    expect(typologyFromStepLayer("wall", "test.registry.profiled")).toBe("t.wall");
    expect(typologyFromStepLayer("Unlisted", "test.registry.profiled")).toBe("t.other");
  });

  it("routes a namespaced layer to the profile owning that domain", () => {
    registerImportProfile("test.registry.namespaced", { layerTypology: { column: typology("t.column") }, fallbackTypology: typology("t.other"), namespacedDomain: "bim" });
    expect(typologyFromStepLayer("BIM::Columns", "test.registry.profiled-elsewhere")).toBe("t.column");
  });

  it("reports a missing profile instead of answering an empty typology", () => {
    const failure = (() => {
      try {
        typologyFromStepLayer("Beams", "test.registry.unregistered");
      } catch (error) {
        return error;
      }
      return undefined;
    })();
    expect(failure).toBeInstanceOf(ImportProfileMissingError);
    const missing = failure as ImportProfileMissingError;
    expect(missing.code).toBe("cad.import-profile.missing");
    expect(missing.modelDefinitionId).toBe("test.registry.unregistered");
    expect(missing.layerName).toBe("Beams");
  });
});
