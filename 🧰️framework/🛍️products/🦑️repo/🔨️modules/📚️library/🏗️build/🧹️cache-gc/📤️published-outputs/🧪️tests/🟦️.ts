/** 📤️ Contract: of the published outputs of one tool and mode only the declared number of newest builds stays, an older one is retired once it is old enough and neither it nor a pinned copy of it is held, a pin without its publication goes once old, and a name or marker nothing vouches for stays; the verdict equals the fixture and an independent Python model, and the collection removes superseded outputs on disk while the newest, the young, the held and the foreign stay.
 * @see ../🧬️schema/🔣️.json */
import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {existsSync,mkdirSync,mkdtempSync,readFileSync,rmSync,utimesSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {testPythonV1} from "../../../../../../../../🔨️modules/🏃️process/🧪️testing/🧰️toolchain/🟦️.ts";
import {acquireResourceLease} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import {retirePublishedOutputsV1,retiredPublishedOutputsV1,type PublishedOutputFactV1} from "../🟦️.ts";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import fixture from "./🔣️.json" with {type:"json"};

type Case=Readonly<{name:string;facts:Readonly<{present:readonly PublishedOutputFactV1[]}>;expected:Readonly<{retire:readonly string[];keep:Readonly<Record<string,string>>}>}>;
const cases=fixture.cases as readonly Case[],policy=schema.properties.policy.properties,python=testPythonV1()??"python3",HOUR=3_600_000,DAY=24*HOUR;
const verdict=(facts:Case["facts"])=>{const {retire,keep}=retiredPublishedOutputsV1(facts);return {retire:[...retire],keep:{...keep}};};

test("every fixture case has its declared verdict",()=>{for(const row of cases)expect({name:row.name,...verdict(row.facts)}).toEqual({name:row.name,...row.expected});});

test("the verdicts equal an independent Python model",()=>{
 const result=spawnSync(python,["-I",join(import.meta.dir,"🐍️.py"),policy.keyPattern.const,JSON.stringify(policy.modes.const),String(policy.minimumAgeMilliseconds.const),String(policy.keepNewest.const),String(policy.maximumRetiredPerRun.const)],{input:JSON.stringify(fixture),encoding:"utf8"});
 expect(result.status).toBe(0);
 expect(JSON.parse(result.stdout)).toEqual(cases.map(row=>verdict(row.facts)));
});

const key=(letter:string):string=>letter.repeat(20),past=(path:string,ageMs:number):void=>{const at=(Date.now()-ageMs)/1000;utimesSync(path,at,at);};
function publish(store:string,letter:string,mode:string,owner:string,ageMs:number,pins:readonly string[]=[]):string{
 const directory=join(store,policy.directory.const,key(letter),mode);
 mkdirSync(directory,{recursive:true});
 writeFileSync(join(directory,"tool"),"x".repeat(4096));
 writeFileSync(join(directory,policy.marker.const),JSON.stringify({version:1,owner,files:["tool"]}));
 for(const entry of [join(directory,"tool"),join(directory,policy.marker.const),directory])past(entry,ageMs);
 for(const digest of pins){
  const pin=join(store,policy.pinDirectories.const[0],key(letter),mode,digest);
  mkdirSync(pin,{recursive:true});writeFileSync(join(pin,"tool"),"x".repeat(4096));
  for(const entry of [join(pin,"tool"),pin,join(pin,".."),join(pin,"..","..")])past(entry,ageMs);
 }
 return directory;
}
const pinOf=(store:string,letter:string,mode:string,digest:string):string=>join(store,policy.pinDirectories.const[0],key(letter),mode,digest);

test("the collection retires superseded outputs on disk and keeps the newest, the young, the held and the foreign",async()=>{
 const store=mkdtempSync(join(tmpdir(),"semio-published-")),leases=mkdtempSync(join(tmpdir(),"semio-published-leases-")),signal=new AbortController().signal,holders:{release():void|Promise<void>}[]=[];
 try{
  const repo="tools/repo/Cargo.toml",mcp="tools/mcp/Cargo.toml",describe="tools/describe/Cargo.toml";
  const newest=publish(store,"a","release",repo,DAY,["d1"]),second=publish(store,"b","release",repo,2*DAY,["d2"]),old=publish(store,"c","release",repo,3*DAY,["d3"]),older=publish(store,"d","release",repo,4*DAY,["d4","d5"]);
  const pair=join(store,policy.pinDirectories.const[1],key("c"),"release","p1");mkdirSync(pair,{recursive:true});writeFileSync(join(pair,"tool"),"x");for(const entry of [join(pair,"tool"),pair,join(pair,".."),join(pair,"..","..")])past(entry,3*DAY);
  const sole=publish(store,"e","prototype",repo,40*DAY),other=publish(store,"f","prototype","tools/other/Cargo.toml",40*DAY),describeNewest=publish(store,"2","prototype",describe,HOUR/6),describeSecond=publish(store,"3","prototype",describe,HOUR/3),youngSuperseded=publish(store,"1","prototype",describe,HOUR/2);
  const heldPublication=publish(store,"4","prototype",mcp,10*DAY),heldPinned=publish(store,"5","prototype",mcp,11*DAY,["h1"]),mcpNewest=publish(store,"6","prototype",mcp,DAY),mcpSecond=publish(store,"7","prototype",mcp,2*DAY);
  const unowned=join(store,policy.directory.const,key("8"),"release");mkdirSync(unowned,{recursive:true});writeFileSync(join(unowned,policy.marker.const),"{");past(unowned,60*DAY);
  const orphanPin=pinOf(store,"9","release","o1");mkdirSync(orphanPin,{recursive:true});writeFileSync(join(orphanPin,"tool"),"x");for(const entry of [join(orphanPin,"tool"),orphanPin,join(orphanPin,".."),join(orphanPin,"..","..")])past(entry,5*DAY);
  const foreign=join(store,policy.directory.const,"notes","release");mkdirSync(foreign,{recursive:true});past(foreign,60*DAY);
  holders.push(await acquireResourceLease({directory:leases,resource:"artifact:"+heldPublication,mode:"shared",signal,timeoutMs:0}));
  holders.push(await acquireResourceLease({directory:leases,resource:"artifact:"+pinOf(store,"5","prototype","h1"),mode:"shared",signal,timeoutMs:0}));
  const planned=await retirePublishedOutputsV1(store,leases,true,"en",signal);
  expect(planned).toContain("Would retire");
  for(const kept of [old,older,orphanPin])expect(existsSync(kept)).toBe(true);
  const done=await retirePublishedOutputsV1(store,leases,false,"en",signal);
  expect(done).toContain("Retired");
  for(const stays of [newest,second,sole,other,youngSuperseded,describeNewest,describeSecond,mcpNewest,mcpSecond,heldPublication,heldPinned,pinOf(store,"5","prototype","h1"),unowned,foreign,join(store,policy.pinDirectories.const[0],key("a"),"release","d1"),join(store,policy.pinDirectories.const[0],key("b"),"release","d2")])expect(existsSync(stays)).toBe(true);
  for(const gone of [old,older,orphanPin,join(store,policy.pinDirectories.const[0],key("c")),join(store,policy.pinDirectories.const[1],key("c")),join(store,policy.pinDirectories.const[0],key("d")),join(store,policy.directory.const,key("c")),join(store,policy.directory.const,key("d"))])expect(existsSync(gone)).toBe(false);
  expect(existsSync(join(store,policy.directory.const,key("c"),"release"))).toBe(false);
  expect(readFileSync(join(newest,"tool"),"utf8").length).toBe(4096);
  expect(await retirePublishedOutputsV1(store,leases,false,"de",signal)).toContain("behalten");
 }finally{for(const holder of holders)await holder.release();rmSync(store,{recursive:true,force:true});rmSync(leases,{recursive:true,force:true});}
});

test("a store without publications and a cancelled collection decide nothing",async()=>{
 const store=mkdtempSync(join(tmpdir(),"semio-published-")),leases=mkdtempSync(join(tmpdir(),"semio-published-leases-"));
 try{
  expect(await retirePublishedOutputsV1(store,leases,false,"en",new AbortController().signal)).toBe(policy.messages.properties.none.properties.en.const);
  const stale=publish(store,"c","release","tools/repo/Cargo.toml",9*DAY),keep=[publish(store,"a","release","tools/repo/Cargo.toml",DAY),publish(store,"b","release","tools/repo/Cargo.toml",2*DAY)],stop=new AbortController();stop.abort();
  await expect(retirePublishedOutputsV1(store,leases,false,"en",stop.signal)).rejects.toThrow();
  expect(existsSync(stale)).toBe(true);for(const row of keep)expect(existsSync(row)).toBe(true);
 }finally{rmSync(store,{recursive:true,force:true});rmSync(leases,{recursive:true,force:true});}
});

test("the Cargo image collection runs the retirement of superseded outputs",()=>{
 const source=readFileSync(join(import.meta.dir,"..","..","⌨️command","🟦️.ts"),"utf8");
 expect(source).toContain("retirePublishedOutputsV1");
 expect(source).toContain("📤️published-outputs/🟦️.ts");
});
