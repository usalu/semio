import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import fixture from "./🔣️.json";
import {withBrowserBuildCatalogV1} from "../../🟦️.ts";
test("browser build selects its catalog and restores caller environment",async()=>{
 using db=new Database(":memory:");
 for(const row of fixture.cases){
  const environment:Record<string,string|undefined>={};if(row.original!==null)environment.SEMIO_PLUGIN_CATALOG=row.original;let calls=0;
  const result=await withBrowserBuildCatalogV1(environment,async()=>{calls++;return row.selected;},async()=>environment.SEMIO_PLUGIN_CATALOG);
  const oracle=db.query("select coalesce(?1,?2) catalog").get(row.original,row.selected) as {catalog:string};
  expect(result).toBe(oracle.catalog);expect(result).toBe(row.expected);expect(calls).toBe(row.calls);
  expect(environment.SEMIO_PLUGIN_CATALOG??null).toBe(row.original);
 }
 const environment:Record<string,string|undefined>={};
 await expect(withBrowserBuildCatalogV1(environment,async()=>"/workspace/catalog",async()=>{throw Error("failed");})).rejects.toThrow();
 expect(environment.SEMIO_PLUGIN_CATALOG).toBeUndefined();
});
