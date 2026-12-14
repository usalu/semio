import { readFileSync } from "node:fs";
import { resolve, join } from "node:path";
const root = resolve(import.meta.dir, "../../../../../../..");
const { decodePackValue, packValueToExactJson } = await import("@semio-tech/framework-os");
const owner = await import(join(root, "🌎️hub/🏗️bootstrap/🧾️provenance/🧭️bootstrap-selection/🟦️.ts"));
const registry = JSON.parse(readFileSync(join(root, "✏️s/🧑‍💻dev/🧩️catalog/🤖️generated/🔌️plugins.json"), "utf8"));
const variants = ["sourcing", "sourcing,space", "stdio,stdio-text,gis,sourcing,space"];
for (const variant of variants) {
  const roots = owner.trustedBootstrapSelectPackages(variant);
  const selection = owner.trustedBootstrapExpandExtensionsV1(root, roots);
  const claims = owner.trustedBootstrapCommittedClaimsV1(root, selection);
  const descriptors = selection.map((spec) => {
    const row = registry.find((entry) => entry.pluginId === spec.pluginId);
    const descriptor = JSON.parse(readFileSync(join(root, row.cratePath, "../..", "🔣️.json"), "utf8"));
    const manifest = descriptor.manifest;
    const pack = packValueToExactJson(decodePackValue(readFileSync(join(root, row.cratePath, "../..", "🛂️.descriptor.semio"))));
    return { ...spec, spec, descriptor, packOwned: owner.trustedBootstrapDescriptorKindsV1(pack).map(({id, schema}) => ({id, schema})), packHosted: (pack.manifest.hostedArtifactKinds ?? []).map(({id, schema, owner}) => ({id, schema, owner})), linkedCodecRegistryPresent: spec.linkedCodecRegistry !== null && require("node:fs").existsSync(join(root, spec.linkedCodecRegistry)), owned: owner.trustedBootstrapDescriptorKindsV1(descriptor).map(({id, schema}) => ({id, schema})), hosted: (manifest.hostedArtifactKinds ?? []).map(({id, schema, owner}) => ({id, schema, owner})), apps: (manifest.apps ?? []).map(({id, role, dialect, io}) => ({id, role, dialect, schema: io?.artifactSchema})) };
  });
  const findings = owner.trustedBootstrapSelectionFindingsV1(owner.trustedBootstrapProfileIdV1(roots), descriptors);
  const gates = {};
  for (const [name, run] of [["committedClaims", () => owner.trustedBootstrapPreflightDescriptorsV1(root, selection)], ["shippedComponents", () => owner.trustedBootstrapPreflightComponentsV1(root, selection)]]) {
    try { run(); gates[name] = "passed"; } catch (error) { gates[name] = String(error); }
  }
  console.log(JSON.stringify({variant, profileId: owner.trustedBootstrapProfileIdV1(roots), selection: descriptors.map(({spec, owned, hosted, apps, packOwned, packHosted}) => ({id: spec.pluginId, package: spec.componentPackageId, linkedCodecRegistry: spec.linkedCodecRegistry, extensionOf: spec.extensionOf ?? null, owned, hosted, packOwned, packHosted, apps})), claims: claims.map(({spec, claims}) => ({id: spec.pluginId, claims})), findings, gates}));
}
