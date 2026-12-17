import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {playgroundCutFacetDataV1} from "../🟦️.ts";
import fixture from "./xlsx-facet.json" with {type:"json"};
test("only held S XLSX receives its no-Puzzle facet",()=>{const db=new Database(":memory:");try{for(const row of fixture){const selected=Boolean((db.query("select ?1='s' and ?2='xlsx'").values(row.variant,row.scope)[0] as unknown[])[0]),actual=playgroundCutFacetDataV1({variant:row.variant,sourceCutComponent:row.scope});expect(selected).toBe(row.xlsx);expect(actual.engineFacet).toBe(row.facet);expect(actual.sourceCutComponent==="xlsx").toBe(selected);}}finally{db.close();}});
