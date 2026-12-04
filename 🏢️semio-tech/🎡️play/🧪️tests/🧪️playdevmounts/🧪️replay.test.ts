import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import {join,relative,resolve} from "node:path";
import {builtPluginModulesRootIn} from "@semio-tech/framework-os-dev/activation";
import {playDevStaticDirMounts} from "../../🔨️modules/🧩️runtime/📦️assets/🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};
import fixture from "./🔣️replay.json" with {type:"json"};

test("private replay serves its own component and seeded support routes",()=>{
 expect(new Ajv().validate(schema,fixture)).toBe(true);
 const workspace=resolve("fixture"), normalize=(path:string)=>path.replaceAll("\\","/"), built=normalize(relative(workspace,builtPluginModulesRootIn(workspace,fixture.profile))), replay=join(workspace,fixture.replay), extension=(name:string)=>join(workspace,"installed",name);
 const normal=playDevStaticDirMounts(workspace,extension,fixture.profile), privateMounts=playDevStaticDirMounts(workspace,extension,fixture.profile,undefined,replay);
 const db=new Database(":memory:");
 const oracle=db.query("SELECT CASE WHEN substr(?1,1,length(?2)+1)=?2||'/' THEN ?3||substr(?1,length(?2)+1) ELSE ?1 END AS root");
 let moved=0;for(let index=0;index<normal.length;index++){
  const before=normal[index]!,after=privateMounts[index]!,expected=oracle.get(normalize(before.root),built,fixture.replay) as {root:string};
  expect(after.route).toBe(before.route);expect(normalize(after.root)).toBe(expected.root);if(after.root!==before.root)moved++;
 }
 expect(moved).toBeGreaterThan(2);expect(privateMounts.find(row=>row.route.endsWith("/🪞️vendor"))?.root).toBe(normal.find(row=>row.route.endsWith("/🪞️vendor"))?.root);db.close();
});
