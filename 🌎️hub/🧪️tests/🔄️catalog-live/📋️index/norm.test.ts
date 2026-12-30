/** 📕️ The live Norm group uses the same component identities in the Hub and browser. */
import { expect, test } from "bun:test";
import Ajv from "ajv";
import { readFileSync } from "node:fs";
import { decodeDescriptorPairBytesV1, validateSemanticCatalogDescriptorValue } from "@semio-tech/plugin-registry/catalog-verification/descriptor-pair";
import manifestSchema from "../../../../🧰️framework/🔨️modules/🛂️manifest/🧬️schema/🔣️.json" with { type: "json" };
import siteCatalog from "../../../../🏢️semio-tech/📕️norms/📇️catalog/🔣️.json" with { type: "json" };
import mountedGroups from "../🌐️play/🔣️.json" with { type: "json" };
import groups from "./🔣️.json" with { type: "json" };

test("the mounted Norm recipe admits six independently loadable provider identities", () => {
  const validateTags = new Ajv({ strict: false }).addSchema(manifestSchema).getSchema(
    `${manifestSchema.$id}#/$defs/PluginTags`,
  );
  if (!validateTags) throw Error("The shared manifest schema must define plugin tags");
  expect(mountedGroups.filter(group => group.tag === "norm")).toEqual([{ tag: "norm", anchor: "norm-energy", retained: [] }]);
  for (const group of mountedGroups) if (group.tag in groups) expect(groups[group.tag as keyof typeof groups]).toContain(group.anchor);
  const owners = siteCatalog.contributions.flatMap(contribution => contribution.packageRoots);
  const descriptors = owners.map(owner => {
    const root = new URL(`../../../../${owner}/`, import.meta.url);
    return decodeDescriptorPairBytesV1(
      readFileSync(new URL("🔣️.json", root)),
      readFileSync(new URL("🛂️.descriptor.semio", root)),
    );
  });
  expect(descriptors.map(({ entry }) => entry.pluginId).sort()).toEqual(groups.norm);
  for (const { entry, record } of descriptors) {
    validateSemanticCatalogDescriptorValue(entry, record);
    const { manifest } = record;
    expect(record.role).toBe("plugin");
    expect(entry.packageId).toBe(`semio:${entry.pluginId}`);
    expect(manifest.dependencies ?? []).toEqual([]);
    expect(validateTags(manifest.tags)).toBe(true);
    expect(manifest.tags).toContain("norm");
  }
});
