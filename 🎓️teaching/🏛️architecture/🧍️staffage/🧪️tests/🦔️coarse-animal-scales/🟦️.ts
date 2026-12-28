import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import Ajv from "ajv";
import { describe, expect, it } from "vitest";
import { validateAsset } from "../../🔨️modules/🗂️catalog/🟦️.ts";
import type { Asset } from "../../🧬️schema/🟦️.ts";

const root = resolve(import.meta.dirname, "../..");
const document = (name: string) => JSON.parse(readFileSync(resolve(root, `🗂️catalog/🐕️animals/${name}/🔣️.json`), "utf8")) as { asset: Asset };

describe("coarse animal scales", () => {
  it("satisfies the catalog rules and independent JSON schema", () => {
    const schema = JSON.parse(readFileSync(resolve(root, "🧬️schema/🔣️.json"), "utf8"));
    const ajv = new Ajv({ strict: false, allErrors: true });
    ajv.addSchema(schema, "staffage");
    const validate = ajv.getSchema("staffage#/$defs/AssetDocument")!;
    for (const name of ["hedgehog", "domestic-cat", "herring-gull", "mallard-duck"]) {
      const value = document(name);
      expect(validate(value), `${name}: ${ajv.errorsText(validate.errors)}`).toBe(true);
      expect(validateAsset(value.asset), name).toEqual([]);
    }
  });
  it("records the elliptical stress-section relationship independently", () => {
    const asset = document("domestic-cat").asset;
    const bone = asset.rig.bones.find((entry) => entry.id === "humerus-fn")!;
    const section = bone.section!;
    const volume = asset.volumes["500"];
    if (volume.status !== "authored") throw new Error("missing volume");
    const shaft = volume.structure.find((entry) => entry.id === "near-humerus")!;
    if (!("kind" in shaft) || shaft.kind !== "loft") throw new Error("missing shaft");
    const station = shaft.sections.find((entry) => Math.abs(Math.PI * entry.rx * entry.ry - section.areaM2) < 1e-12)!;
    expect(station.exponent).toBe(2);
    expect(section.secondMomentM4).toBeCloseTo(section.areaM2 * section.extremeFibreM ** 2 / 4, 14);
  });
});
