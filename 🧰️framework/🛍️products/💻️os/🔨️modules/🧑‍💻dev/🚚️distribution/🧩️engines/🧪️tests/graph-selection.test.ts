import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import fixture from "./🧫️fixtures/graph-selection.json" with {type:"json"};
import { distributionGraphEngineSelectionV1 } from "../🟦️.ts";
import { frameworkOsDistributionEngineOwnersV1, frameworkOsEngineDeliveriesV1 } from "../../../🏗️builder/🌐️vite/📥️artifacts/🕸️engines/🟦️.ts";

test("graph prerequisites follow declared site engines", () => {
 const db=new Database(":memory:");
 try {
  const deliveries=frameworkOsEngineDeliveriesV1("/products",{version:1,mode:"release",facet:"distribution"});
  for(const row of fixture) {
   const actual=distributionGraphEngineSelectionV1(row.site ?? undefined,row.fallback ?? undefined);
   expect(actual.selected ?? null).toEqual(row.selected);
   const expected=deliveries.filter(engine=>row.selected===null||engine.id==="graph"||Boolean((db.query("select exists(select 1 from json_each(?1) where value=?2) as selected").get(JSON.stringify(row.selected),engine.id) as {selected:number}).selected)).map(engine=>engine.sourceOwner);
   expect(frameworkOsDistributionEngineOwnersV1(undefined,actual.selected)).toEqual(expected);
  }
  expect(()=>distributionGraphEngineSelectionV1({engines:["unknown"]},undefined)).toThrow();
 } finally {db.close()}
});
