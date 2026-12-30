import { test, expect } from "bun:test";
import { encodeGroupedPluginModuleV1, readGroupedPluginModuleV1 } from "../../../../../../../🌎️hub/🏗️bootstrap/🧾️provenance/🗃️bootstrap-bundle/🧩️grouped-module/🟦️.ts";
import fixture from "../../../../../../../🌎️hub/🏗️bootstrap/🧾️provenance/🗃️bootstrap-bundle/🧩️grouped-module/🧪️tests/🔣️.json" with { type: "json" };
import { decodeTrustedPluginModuleBundleV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/📦️deployment/🧬️schema/🟦️.ts";

test("real grouped encoder output is rejected by current singleton browser decoder", () => {
  const data = readGroupedPluginModuleV1(fixture.data, fixture.expected);
  const bytes = encodeGroupedPluginModuleV1(data, fixture.expected);
  const text = new TextDecoder().decode(bytes);
  expect(text.endsWith("\n")).toBe(true);
  expect(Object.keys(JSON.parse(text))).toEqual(["schema","pluginId","packageId","version","sourceCutDigest","descriptorSha256","defaultComponent","moduleDirectory","entry","factories","files"]);
  const first = fixture.expected.factories[0]!;
  expect(() => decodeTrustedPluginModuleBundleV1(bytes, { pluginId: data.pluginId, packageId: data.packageId, version: data.version, componentSha256: first.componentSha256, descriptorByteSha256: data.descriptorSha256, receiptSha256: first.receiptSha256 })).toThrow();
});
