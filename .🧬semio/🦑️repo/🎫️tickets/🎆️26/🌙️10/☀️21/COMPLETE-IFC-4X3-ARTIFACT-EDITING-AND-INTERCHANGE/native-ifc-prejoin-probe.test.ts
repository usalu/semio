import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import {readFileSync} from "node:fs";
import {inspectPreJoinSeed} from "./native-ifc-prejoin-probe";
const root=process.cwd()+"/✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/";
const blank=readFileSync(root+"✏️editor/blank.ifc"), demo=readFileSync(root+"📚️examples/🎬️demo/🏗️.ifc");
const binding={spaceId:"space",documentId:"document",instanceId:"instance",windowId:"window"};
function owner(file=demo,heads:(number|string|null)[]=[3,3]){
 let i=0;
 return {signal:new AbortController().signal,session:{page:{},context:{}},binding,scope:async()=>({...binding}),head:async()=>heads[Math.min(i++,heads.length-1)],localExport:async()=>file};
}
test("optional seed cannot run or invent a capability",async()=>{
 expect(await inspectPreJoinSeed({kind:"disabled"})).toEqual({status:"disabled"});
 expect((await inspectPreJoinSeed({kind:"seed"})).status).toBe("unsupported");
});
test("local observation reads dynamic identity, without asserting provenance",async()=>{
 const result=await inspectPreJoinSeed({kind:"observe",phase:"seed",previousHead:1,name:"Demo Wall"},owner());
 expect(result.status).toBe("local-observation");if(result.status!=="local-observation")throw Error();
 expect(result.head).toBe(3);expect(result.authoritativeArtifactReadback).toBe(false);
 const db=new Database(":memory:");
 db.run("CREATE TABLE lines (s TEXT)");for(const line of demo.toString().split(/\r?\n/u))db.run("INSERT INTO lines VALUES (?)",[line.trim()]);
 const row=db.query("SELECT s FROM lines WHERE s LIKE '#%=IFCWALL(%'").get() as {s:string};
 const m=/^#(\d+)=IFCWALL\('([^']+)'/u.exec(row.s);expect(m).not.toBeNull();expect(result.wall?.expressId).toBe(m![1]);expect(result.wall?.globalId).toBe(m![2]);db.close();
 const genesis=await inspectPreJoinSeed({kind:"observe",phase:"genesis"},owner(blank,[0,0]));
 expect(genesis.status).toBe("local-observation");if(genesis.status==="local-observation")expect(genesis.wall).toBeNull();
});
test("rejects stale head, changed head, identity and actor handle",async()=>{
 const req={kind:"observe",phase:"seed",previousHead:3,name:"Demo Wall"} as const;
 await expect(inspectPreJoinSeed(req,owner(demo,[3,3]))).rejects.toThrow("did not advance");
 await expect(inspectPreJoinSeed({...req,previousHead:1},owner(demo,[3,4]))).rejects.toThrow("head changed");
 const bad=owner();bad.scope=async()=>({...binding,documentId:"other"});
 await expect(inspectPreJoinSeed({...req,previousHead:1},bad)).rejects.toThrow("scope changed");
 const changed=owner();changed.localExport=async()=>{changed.session.page={};return demo};
 await expect(inspectPreJoinSeed({...req,previousHead:1},changed)).rejects.toThrow("handle changed");
 await expect(inspectPreJoinSeed({...req,previousHead:1,name:"Missing"},owner())).rejects.toThrow("matching IFCWALL");
 await expect(inspectPreJoinSeed({kind:"observe",phase:"genesis"},owner(blank,[1,1]))).rejects.toThrow("not zero");
});

test("language-neutral head cases match independent SQLite",async()=>{
 const cases=await Bun.file(import.meta.dir+"/native-ifc-prejoin-cases.json").json();
 const db=new Database(":memory:");
 const q=db.query("SELECT ?1=?2 AND CASE WHEN ?3='genesis' THEN ?1=0 ELSE ?1>?4 END AS ok");
 for(const c of cases){
  const request=c.phase==="genesis"?{kind:"observe",phase:"genesis"}:{kind:"observe",phase:"seed",previousHead:c.previous,name:"Demo Wall"};
  let accepted=true;try{await inspectPreJoinSeed(request as any,owner(c.phase==="genesis"?blank:demo,[c.before,c.after]))}catch{accepted=false}
  expect(accepted).toBe(c.allowed);
  expect(Boolean((q.get(c.before,c.after,c.phase,c.previous) as {ok:number}).ok)).toBe(c.allowed);
 }
 db.close();
});
