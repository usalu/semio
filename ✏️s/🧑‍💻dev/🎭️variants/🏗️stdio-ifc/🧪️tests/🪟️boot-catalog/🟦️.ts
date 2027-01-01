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

test("native IFC boot retains distinct same-origin component modules",()=>{
 const base=new URL("https://ifc.semio-tech.com/");
 const first=new URL(fixture.session.plugins[0]!.moduleUrl,base);
 using db=new Database(":memory:");
 const admitted=db.query("select (?1=?2 and ?3=?4 and ?5='' and ?6='' and ?7<>?8) as pass");
 for(const row of fixture.moduleUrls){
  const module=new URL(row.url,base);
  const witness=admitted.get(module.origin,base.origin,module.protocol,base.protocol,module.username+module.password,module.hash,module.href,first.href) as {pass:number};
  expect(Boolean(witness.pass),row.id).toBe(row.admitted);
  const session={...fixture.session,plugins:[fixture.session.plugins[0]!,{...fixture.session.plugins[1]!,moduleUrl:row.url}]};
  const resolve=()=>preparedIfcBootCatalogV1(fixture.entries,fixture.playgrounds,session,fixture.session.variant,base.href);
  if(row.admitted)expect(resolve().targets[1]?.moduleUrl,row.id).toBe(module.href);
  else expect(resolve,row.id).toThrow();
 }
});
