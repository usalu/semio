import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import {preparedIfcBootCatalogV1} from "../../🧩️session-catalog/🟦️.ts";
import fixture from "./🔣️.json";
test("IFC boot binds the exact prepared component closure",()=>{
 const result=preparedIfcBootCatalogV1(fixture.entries,fixture.playgrounds,fixture.session,fixture.session.variant,"https://ifc.semio-tech.com/");
 using db=new Database(":memory:");
 const oracle=db.query(`SELECT json_extract(value, '$.pluginId') AS id FROM json_each(?1) ORDER BY key`).all(JSON.stringify(fixture.session.plugins)) as {id:string}[];
 expect(result.targets.map(row=>row.pluginId)).toEqual(oracle.map(row=>row.id));
 expect(fixture.entries[1]?.cratePath).toBe("owner/stdio-bim");
 expect(result.playgrounds[0]?.app).toBe(fixture.session.defaultAppId);
 expect(()=>preparedIfcBootCatalogV1(fixture.entries,fixture.playgrounds,{...fixture.session,plugins:[fixture.session.plugins[1]]},fixture.session.variant,"https://ifc.semio-tech.com/")).toThrow();
 expect(()=>preparedIfcBootCatalogV1(fixture.entries,fixture.playgrounds,{...fixture.session,defaultAppId:"wrong"},fixture.session.variant,"https://ifc.semio-tech.com/")).toThrow();
});
