import{Database}from"bun:sqlite";
import pressure from"./📉️pressure.json";
import{afterAll,expect,test}from"bun:test";
import{existsSync,mkdirSync,mkdtempSync,readdirSync,realpathSync,renameSync,rmSync,symlinkSync,utimesSync,writeFileSync}from"node:fs";
import{tmpdir}from"node:os";
import{dirname,join}from"node:path";
import Ajv from"ajv";
import{runToolSyncV1}from"../../../../../../../../../../../../../../🔨️modules/🏃️process/🧰️tools/🟦️.ts";
import{processIdentityOfV1}from"../../../../../../../../../../../../../../🔨️modules/🏃️process/🔖️identity/🟦️.ts";
import cases from"./🧫️cases.json";
import closures from"../../../🧬️schema/🔣️.json";
import{planSupersededProgressRetirementV1}from"../../../🪟️policy/🟦️.ts";

const scan=await import(new URL("../../🔎️scan/🟦️.ts",import.meta.url).href) as typeof import("../../🔎️scan/🟦️.ts");
const roots:string[]=[],oracle=join(import.meta.dir,"🐍️.py"),HOUR=3600000;
afterAll(()=>{for(const root of roots)rmSync(root,{recursive:true,force:true});});
const control=(cancelled=()=>false)=>({cancelled,progress:()=>{}});
const port=(busy:ReadonlySet<string>=new Set(),taken:string[]=[])=>({async hold<T>(_kind:"selection",identity:string,body:()=>Promise<T>){taken.push(identity);return busy.has(identity)?{held:false as const}:{held:true as const,value:await body()};}});
const id=(n:number)=>n.toString(16).padStart(64,"0");

test("the planner retires every generation but the current one, like the independent Python model",()=>{
 const ajv=new Ajv({strict:false});ajv.addSchema(closures,"closures");const validate=ajv.getSchema("closures#/definitions/ProgressPlan")!;
 for(const row of cases.cases)expect(validate({nowMs:row.nowMs,protectedMs:row.protectedMs,scopes:row.scopes}),JSON.stringify(validate.errors)).toBe(true);
 const expected=runToolSyncV1("python",["-I",oracle,join(import.meta.dir,readdirSync(import.meta.dir).find(name=>name.endsWith("cases.json"))!)],{encoding:"utf8",maxBuffer:1<<24});expect(expected.status,expected.stderr).toBe(0);
 const oracleResult=JSON.parse(expected.stdout) as string[][];
 cases.cases.forEach((row,at)=>{const planned=planSupersededProgressRetirementV1({nowMs:row.nowMs,protectedMs:row.protectedMs,scopes:row.scopes});expect(planned,row.id).toEqual(row.retired);expect(oracleResult[at],row.id).toEqual(row.retired);});
 expect(()=>planSupersededProgressRetirementV1({nowMs:1,protectedMs:1,scopes:[{identity:id(1),bytes:1,newestMs:1,holder:"dead"},{identity:id(1),bytes:1,newestMs:1,holder:"dead"}]})).toThrow();
 expect(()=>planSupersededProgressRetirementV1({nowMs:1,protectedMs:1,scopes:[{identity:"x",bytes:1,newestMs:1,holder:"dead"}]})).toThrow();
});

test("a superseded generation goes whatever the quota, the pins and the plans, the current generation and every selection stay, and a busy or recently written one is skipped",async()=>{
 const now=Date.now(),root=mkdtempSync(join(realpathSync(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir()),"superseded-progress-"));roots.push(root);
 const put=(path:string,bytes:number,ageMs:number)=>{mkdirSync(dirname(path),{recursive:true});writeFileSync(path,Buffer.alloc(bytes,1));const at=(now-ageMs)/1000;utimesSync(path,at,at);};
 const scope=(n:number,ageMs:number,holder:"live"|"dead"|"none")=>{const dir=join(root,"inference","progress",id(n));put(join(dir,"0a.pack"),400,ageMs);put(join(dir,"0b.pack"),100,ageMs);if(holder!=="none"){const file=join(dir,"holder.json");writeFileSync(file,JSON.stringify({version:1,holders:holder==="live"?[processIdentityOfV1(process.pid)]:[{pid:2147483646,startMs:1}]}));const at=(now-ageMs)/1000;utimesSync(file,at,at);}put(join(root,"inference","selections",id(n),"inference","emoji-project-json.publication.json"),300,ageMs);};
 scope(1,5*HOUR,"dead");scope(2,4*HOUR,"dead");scope(3,HOUR,"live");scope(4,30000,"dead");scope(5,6*HOUR,"dead");scope(6,7*HOUR,"dead");
 const taken:string[]=[],dead=JSON.stringify({version:1,holders:[{pid:2147483646,startMs:1}]}).length;
 const plan=await scan.retireSupersededBuildGraphProgressV1(root,port(new Set(),taken),control(),{dryRun:true,now});
 expect(plan).toMatchObject({scopes:6,retiredScopes:4,retiredFiles:0,busy:0,cancelled:false});expect(plan.retiredBytes).toBe(4*500+4*dead);expect(taken).toEqual([]);
 expect(readdirSync(join(root,"inference","progress")).length).toBe(6);
 const done=await scan.retireSupersededBuildGraphProgressV1(root,port(new Set([id(6)]),taken),control(),{now});
 expect(done).toMatchObject({scopes:6,retiredScopes:3,busy:1,kept:3,cancelled:false});expect(done.retiredBytes).toBe(3*500+3*dead);expect(done.retiredFiles).toBe(9);
 expect(readdirSync(join(root,"inference","progress")).sort()).toEqual([id(3),id(4),id(6)].sort());
 expect(readdirSync(join(root,"inference","selections")).length).toBe(6);expect(existsSync(join(root,"inference","selections",id(1),"inference","emoji-project-json.publication.json"))).toBe(true);
 const again=await scan.retireSupersededBuildGraphProgressV1(root,port(),control(),{now});
 expect(again).toMatchObject({scopes:3,retiredScopes:1,kept:2});expect(readdirSync(join(root,"inference","progress")).sort()).toEqual([id(3),id(4)].sort());
});

test("without a living holder only the newest generation is kept, and an excluded namespace counts as current",async()=>{
 const now=Date.now(),root=mkdtempSync(join(realpathSync(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir()),"superseded-progress-"));roots.push(root);
 for(const[n,age]of[[1,9],[2,5],[3,2]]as const){const path=join(root,"inference","progress",id(n),"0a.pack");mkdirSync(dirname(path),{recursive:true});writeFileSync(path,Buffer.alloc(10,1));const holder=join(dirname(path),"holder.json");writeFileSync(holder,JSON.stringify({version:1,holders:[{pid:2147483646,startMs:1}]}));const at=(now-age*HOUR)/1000;utimesSync(path,at,at);utimesSync(holder,at,at);}
 const kept=await scan.retireSupersededBuildGraphProgressV1(root,port(),control(),{now,exclude:["selections/"+id(1)]});
 expect(kept).toMatchObject({retiredScopes:2,kept:1});expect(readdirSync(join(root,"inference","progress"))).toEqual([id(1)]);
 const rest=await scan.retireSupersededBuildGraphProgressV1(root,port(),control(),{now});expect(rest).toMatchObject({retiredScopes:0,kept:1});
 expect(await scan.retireSupersededBuildGraphProgressV1(root,port(),control(()=>true),{now,dryRun:true})).toMatchObject({cancelled:true,retiredScopes:0});
});

test("a malformed holder remains untouched even when an older scope is superseded",async()=>{
 const now=Date.now(),root=mkdtempSync(join(realpathSync(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir()),"progress-malformed-"));roots.push(root);
 for(const [n,holder] of [[1,"{"],[2,JSON.stringify({version:1,holders:[processIdentityOfV1(process.pid)]})]] as const){
  const dir=join(root,"inference","progress",id(n));mkdirSync(dir,{recursive:true});writeFileSync(join(dir,"0a.pack"),"data");writeFileSync(join(dir,"holder.json"),holder);
  const at=(now-2*HOUR)/1000;utimesSync(join(dir,"0a.pack"),at,at);utimesSync(join(dir,"holder.json"),at,at);
 }
 const missing=join(root,"inference","progress",id(3));mkdirSync(missing);writeFileSync(join(missing,"0a.pack"),"data");const at=(now-2*HOUR)/1000;utimesSync(join(missing,"0a.pack"),at,at);
 for(const [n,holder] of [[4,{version:1,holders:[]}],[5,{version:1,holders:[{pid:1}]}]] as const){const dir=join(root,"inference","progress",id(n));mkdirSync(dir);writeFileSync(join(dir,"0a.pack"),"data");writeFileSync(join(dir,"holder.json"),JSON.stringify(holder));utimesSync(join(dir,"0a.pack"),at,at);utimesSync(join(dir,"holder.json"),at,at);}
 const result=await scan.retireSupersededBuildGraphProgressV1(root,port(),control(),{now});
 expect(result).toMatchObject({retiredScopes:0,retiredFiles:0});
 expect(existsSync(join(missing,"0a.pack"))).toBe(true);
 expect(existsSync(join(root,"inference","progress",id(1),"0a.pack"))).toBe(true);
});

test("a symlinked scope is never traversed or retired",async()=>{
 const now=Date.now(),root=mkdtempSync(join(realpathSync(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir()),"progress-symlink-"));roots.push(root);
 const base=join(root,"inference","progress"),outside=join(root,"outside");mkdirSync(base,{recursive:true});mkdirSync(outside);writeFileSync(join(outside,"0a.pack"),"keep");const at=(now-2*HOUR)/1000;utimesSync(join(outside,"0a.pack"),at,at);
 symlinkSync(outside,join(base,id(1)),"dir");const live=join(base,id(2));mkdirSync(live);writeFileSync(join(live,"holder.json"),JSON.stringify({version:1,holders:[processIdentityOfV1(process.pid)]}));
 await scan.retireSupersededBuildGraphProgressV1(root,port(),control(),{now});
 expect(existsSync(join(outside,"0a.pack"))).toBe(true);
});

test("a replaced progress ancestor cannot redirect retirement",async()=>{
 const now=Date.now(),root=mkdtempSync(join(realpathSync(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir()),"progress-ancestor-"));roots.push(root);
 const base=join(root,"inference","progress"),outside=join(root,"outside"),id1=id(1),id2=id(2);
 const put=(dir:string,holder:string)=>{mkdirSync(dir,{recursive:true});writeFileSync(join(dir,"0a.pack"),"keep");writeFileSync(join(dir,"holder.json"),holder);const at=(now-2*HOUR)/1000;utimesSync(join(dir,"0a.pack"),at,at);utimesSync(join(dir,"holder.json"),at,at);};
 const dead=JSON.stringify({version:1,holders:[{pid:2147483646,startMs:1}]});put(join(base,id1),dead);put(join(base,id2),JSON.stringify({version:1,holders:[processIdentityOfV1(process.pid)]}));put(join(outside,id1),dead);
 const swap={async hold<T>(_kind:"selection",_identity:string,body:()=>Promise<T>){renameSync(base,base+"-original");symlinkSync(outside,base,"dir");return {held:true as const,value:await body()};}};
 await expect(scan.retireSupersededBuildGraphProgressV1(root,swap,control(),{now})).rejects.toThrow();
 expect(existsSync(join(outside,id1,"0a.pack"))).toBe(true);
});


test("pressure removes only unpinned confirmed-dead recognized progress and preserves owner packs",async()=>{
 const now=Date.now(),root=mkdtempSync(join(realpathSync(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir()),"pressure-dead-"));roots.push(root);
 for(const n of [1,2,3]){const dir=join(root,"inference","progress",id(n));mkdirSync(dir,{recursive:true});for(const [name,value] of [["0a.pack","data"],["holder.json",JSON.stringify({version:1,holders:[{pid:2147483646,startMs:1}]})],...(n===3?[["foreign.txt","data"]]:[])] as string[][]){const path=join(dir,name);writeFileSync(path,value);const at=(now-8*HOUR)/1000;utimesSync(path,at,at);}}
 const owner=join(root,"inference","selections",id(1),"oc","0a.pack");mkdirSync(dirname(owner),{recursive:true});writeFileSync(owner,"owner");
 const pins=()=>({keys:new Set<string>(),groups:new Set(["selections/"+id(1),"selections/"+id(2)]),graceGroups:new Set(["selections/"+id(1)]),sinceMs:undefined});
 const result=await scan.retireSupersededBuildGraphProgressV1(root,port(),control(),{now,allowNewest:true,pins,maximumScopes:1,enough:async()=>false});
 expect(result.retiredScopes).toBe(1);expect(existsSync(join(root,"inference","progress",id(1)))).toBe(false);expect(existsSync(join(root,"inference","progress",id(2)))).toBe(true);expect(existsSync(join(root,"inference","progress",id(3)))).toBe(true);expect(existsSync(owner)).toBe(true);
});


test("pressure planner matches neutral cases and independent SQLite",()=>{
 const db=new Database(":memory:");try{for(const row of pressure){const scopes=row.holders.map((holder,i)=>({identity:id(i+1),bytes:10,newestMs:(i+1)*100,holder})),actual=planSupersededProgressRetirementV1({nowMs:1000,protectedMs:0,allowNewest:row.allowNewest,scopes}),oracle=db.query("select json_group_array(identity) result from (select json_extract(value,'$.identity') identity from json_each(?1) where json_extract(value,'$.holder')='dead' and (?2=1 or json_extract(value,'$.newestMs')<(select max(json_extract(value,'$.newestMs')) from json_each(?1))) order by json_extract(value,'$.newestMs'),identity)").get(JSON.stringify(scopes),Number(row.allowNewest)) as {result:string};expect(actual,row.id).toEqual(row.retired.map(id));expect(actual,row.id).toEqual(JSON.parse(oracle.result));}}finally{db.close();}
});
