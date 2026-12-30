import { test, expect } from "bun:test";
import { Database } from "bun:sqlite";
import Ajv from "ajv";
import law from "./engine-parity.json" with { type: "json" };
import schema from "./engine-parity.schema.json" with { type: "json" };
import { frameworkOsDistributionEngineOwnersV1, frameworkOsEngineDeliveriesV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🏗️builder/🌐️vite/📥️artifacts/🕸️engines/🟦️.ts";
import { distributionArtifactInputsV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🧩️engines/🟦️.ts";
test("producer and admitted reader agree with the independent engine oracle", () => {
 expect(new Ajv({ strict: false }).compile(schema)(law)).toBe(true);
 const db = new Database(":memory:");
 try { for (const row of law.cases) {
  const factories = row.facet === "renderer" ? [] : undefined, selected = row.selected ?? undefined;
  const all = frameworkOsEngineDeliveriesV1("/products", {version:1,mode:"release",facet:row.facet});
  const producers = frameworkOsDistributionEngineOwnersV1(factories, selected);
  const environment = selected === undefined ? {} : { SEMIO_SITE_ENGINES: selected.join(",") };
  const inputs = distributionArtifactInputsV1("/products", "release", environment, factories);
  for (const engine of all) {
   const oracle = db.query("select (?1 is null or ?2 = 'graph' or exists (select 1 from json_each(?1) where value = ?2)) as needed").get(selected === undefined ? null : JSON.stringify(selected), engine.id) as {needed:number};
   expect(producers.includes(engine.sourceOwner), row.id + ":producer:" + engine.id).toBe(Boolean(oracle.needed));
   expect(inputs.some(item => item.path === engine.request.path), row.id + ":reader:" + engine.id).toBe(Boolean(oracle.needed));
  }
 } } finally { db.close(); }
 expect(() => frameworkOsDistributionEngineOwnersV1([], ["unknown"])).toThrow("Unknown engine");
 expect(() => distributionArtifactInputsV1("/products", "release", { SEMIO_SITE_ENGINES: "unknown" }, [])).toThrow("Unknown engine");
});
