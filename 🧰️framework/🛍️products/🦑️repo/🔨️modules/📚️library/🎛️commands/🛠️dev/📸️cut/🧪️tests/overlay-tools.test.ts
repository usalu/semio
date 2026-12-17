import {afterEach,expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {mkdirSync,mkdtempSync,realpathSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import shared from "../../../../../../../../🔨️modules/🏃️process/🏗️build/🏠️machine-state/🧪️tests/🧫️fixtures/shared.json" with {type:"json"};
import {MACHINE_STATE_PROTOCOL_V1,machinePathV1,machineSharedRootV1} from "../../../../../../../../🔨️modules/🏃️process/🏗️build/🏠️machine-state/🟦️.ts";
import {fleetStoreRootV1} from "../../../../🏗️build/🌐️remote-cache/🛰️fleet/🟦️.ts";
import {playgroundChildEnvironmentV1} from "../🟦️.ts";

const live=MACHINE_STATE_PROTOCOL_V1.shared.liveRootEnvironment,saved=process.env[live],roots:string[]=[];
afterEach(()=>{if(saved===undefined)delete process.env[live];else process.env[live]=saved;for(const root of roots.splice(0))rmSync(root,{recursive:true,force:true});});

/** 🧰️ A cut child resolves the pinned tools image and the machine identity of the original checkout and keeps its own graph state.
 * @see ../../🪟️overlay/🟦️.ts */
test("an overlay child reuses the installed tools image and the machine identity of its original",()=>{
 const original=realpathSync(mkdtempSync(join(tmpdir(),"ot-")));roots.push(original);
 const overlay=join(realpathSync(mkdtempSync(join(tmpdir(),"ot-"))),"w");roots.push(join(overlay,".."));
 mkdirSync(join(original,".cache","f"),{recursive:true});mkdirSync(join(overlay,".cache","f"),{recursive:true});
 writeFileSync(join(original,".cache","f","machine.json"),JSON.stringify({version:1,storeRoot:"/fleet/store"}));
 process.env[live]=playgroundChildEnvironmentV1({},overlay,original)[live];
 expect(fleetStoreRootV1(overlay)).toBe("/fleet/store");
 expect(machinePathV1(overlay,".cache","b","t","m","r")).toBe(join(original,".cache","b","t","m","r"));
 expect(machinePathV1(overlay,".cache","b","t","image.json")).toBe(join(original,".cache","b","t","image.json"));
 expect(machinePathV1(overlay,".cache","b","g","m")).toBe(join(overlay,".cache","b","g","m"));
 expect(machinePathV1(overlay,".cache","f","runs")).toBe(join(overlay,".cache","f","runs"));
 delete process.env[live];
 expect(fleetStoreRootV1(overlay)).toBeUndefined();
});

/** 🧮️ The shared-root decision agrees with an independent SQLite evaluation of the authored prefixes on every language-agnostic vector. */
test("every shared vector matches an independent evaluation of the authored prefixes",()=>{
 const db=new Database(":memory:");
 try{
  for(const row of shared){
   const path=row.segments.join("/"),environment=row.live===null?{}:{[live]:row.live};
   const oracle=db.query("select case when ?1 glob '/*' and ?1 not like '%..%' and ?1 not like '%/' and exists(select 1 from json_each(?2) where ?3=value or substr(?3,1,length(value)+1)=value||'/') then ?1 else ?4 end as root").get(row.live,JSON.stringify(MACHINE_STATE_PROTOCOL_V1.shared.prefixes),path,row.workspace) as {root:string};
   expect(machineSharedRootV1(row.workspace,row.segments,environment),row.name).toBe(oracle.root);
   expect(row.root,row.name).toBe(oracle.root);
  }
 }finally{db.close();}
});

test("the authored shared prefixes name the tools image and the machine identity",()=>{
 expect(MACHINE_STATE_PROTOCOL_V1.shared.prefixes).toContain(".cache/b/t");
 expect(MACHINE_STATE_PROTOCOL_V1.shared.prefixes).toContain(".cache/f/machine.json");
});
