/** 🎓️ Publish proofs follow the selected closure, and a closure without `stdio` and `gis` is admitted by the bundle schema, the closure resolver and the Hub binary's sources. */
import { expect, test } from "bun:test";
import Ajv from "ajv";
import { readFileSync } from "node:fs";
import { trustedBootstrapResolveClosure } from "../../../🧮️bootstrap-claims/🟦️.ts";
import { trustedBootstrapProfileIdV1, trustedBootstrapPublishProofNoticesV1, trustedBootstrapPublishProofPlanV1, trustedBootstrapSelectPackages } from "../../🟦️.ts";

const read = (path: string): string => readFileSync(new URL(path, import.meta.url), "utf8");
const fixture = JSON.parse(read("./🔣️.json"));
const catalog = "../../../../../🗿️artifact-authority/🔏️trusted-catalog";

test("the fixture matches its schema", () => {
  expect(new Ajv({ strict: true }).validate(JSON.parse(read("./🧬️schema.json")), fixture)).toBe(true);
});

test("a selection runs exactly the proofs its packages declare and reports the rest in en and de", () => {
  for (const row of fixture.cases) {
    const selection = trustedBootstrapSelectPackages(row.selection);
    const plan = trustedBootstrapPublishProofPlanV1(selection.map((spec) => spec.pluginId));
    expect(plan).toEqual({ applicable: row.applicable, notApplicable: row.notApplicable });
    expect(trustedBootstrapProfileIdV1(selection)).toBe(row.profileId);
    expect(trustedBootstrapPublishProofNoticesV1(plan.notApplicable)).toEqual(row.notApplicable.length ? fixture.notices : []);
  }
});

test("space and remodel resolve from their own descriptors without stdio or gis", () => {
  const identities = trustedBootstrapSelectPackages(fixture.unlinked.selection).map((spec) => ({ pluginId: spec.pluginId, packageId: spec.componentPackageId, version: "0.1.0" }));
  const claims = new Map(identities.map((identity) => {
    const directory = identity.pluginId === "space" ? "🪐️space" : "📸️remodel";
    const manifest = JSON.parse(read(`../../../../../🧩️compositions/${directory}/🧩️component/🔣️.json`)).manifest;
    expect(manifest.dependencies ?? []).toEqual([]);
    return [identity.pluginId, { identity, directDependencies: manifest.dependencies ?? [] }] as const;
  }));
  const sorted = [...identities].sort((left, right) => left.pluginId.localeCompare(right.pluginId));
  const resolved = trustedBootstrapResolveClosure(trustedBootstrapProfileIdV1(trustedBootstrapSelectPackages(fixture.unlinked.selection)), claims as never, sorted);
  expect([...resolved.values()]).toEqual([[], []]);
});

test("the bundle schema admits an unlinked closure", () => {
  const referenced = [
    "../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📇️directory/🧬️schema/🔣️.json",
    "../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖨️describe/🏷️component-receipt/🧬️schema/🔣️.json",
    `${catalog}/🧬️schema/🧩️group-transport/🔣️.json`,
  ];
  const schema = JSON.parse(read(`${catalog}/🧬️schema/🔣️.json`));
  let text = JSON.stringify(JSON.parse(read(`${catalog}/🧪️tests/🧫️fixtures/👥️two-package/🔣️.json`)).bundle);
  for (const [from, to] of Object.entries(fixture.unlinked.replaces)) text = text.replaceAll(from, to as string);
  const bundle = JSON.parse(text);
  const validate = referenced.reduce((ajv, path) => ajv.addSchema(JSON.parse(read(path))), new Ajv({ strict: false, validateFormats: false })).compile(schema);
  expect([validate(bundle), validate.errors ?? []]).toEqual([true, []]);
  expect(bundle.packages.map((record: { pluginId: string }) => record.pluginId).sort()).toEqual(["remodel", "space"]);
});

test("the Hub binary fences stdio and gis only inside the linked profile and binds other packages from their component", () => {
  const validation = read(`${catalog}/🧾️descriptor/📋️bundle-validation/🦀️.rs`);
  expect(validation.match(/plugin_id == "(?:gis|stdio|stdio-text)"/gu)?.length).toBe(3);
  expect(validation.indexOf('profile.id == "local-stdio-stdio-text-gis-open-v1"')).toBeLessThan(validation.indexOf('plugin_id == "gis"'));
  const provider = read("../../../../../🗿️artifact-authority/📇️native-openable-provider/🦀️.rs");
  expect(provider).toContain("return Ok(Vec::new());");
  expect(read("../../../../../💡️inference/📇️catalog/🦀️.rs")).toContain('artifact_creation_selection("s.gis.gismap") else { return Ok(None) }');
});
