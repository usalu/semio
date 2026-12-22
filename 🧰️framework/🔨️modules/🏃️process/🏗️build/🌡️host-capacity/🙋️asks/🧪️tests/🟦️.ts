/** 🙋️ Contract: an ask is one claim of a read on the one budget of its machine, shaped by the schema, alive while its process lives and its heartbeat is kept, withdrawn on clear, and summed into one claim for the pool. Oracle: Ajv, an independent JSON-schema validator. */
import{afterAll,expect,test}from"bun:test";
import Ajv from"ajv";
import{Database}from"bun:sqlite";
import publicationCases from"./publication.json" with{type:"json"};
import{existsSync,mkdtempSync,readFileSync,renameSync,rmSync,writeFileSync,mkdirSync}from"node:fs";
import{tmpdir}from"node:os";
import{join}from"node:path";
import{HOST_ASK_POLICY_V1 as P,createHostAskV1,hostAskClaimV1,hostAskDirectoryV1,hostAskLiveV1,readHostAsksV1}from"../🟦️.ts";
import schema from"../🧬️schema/🔣️.json";
import{ownProcessIdentityV1}from"../../../../🔖️identity/🟦️.ts";

const scratch:string[]=[];
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});
const temp=()=>{const path=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir(),"host-asks-"));scratch.push(path);return path;};
const alive=()=>true;

test("the ask schema agrees with Ajv on a good ask and on every broken field",()=>{
 const ajv=new Ajv({strict:true}),validate=ajv.compile({...schema.definitions.Ask,definitions:undefined});
 const good={version:1,pid:7,key:"owner-a",needMegabytes:4096,alone:true,sinceMs:1,updatedMs:2,heartbeatMilliseconds:1000};
 expect(validate(good)).toBe(true);
 const dir=temp(),writer=createHostAskV1({directory:dir,pid:7,now:()=>2});writer.set({key:"owner-a",needMegabytes:4096,alone:true});
 expect(validate(JSON.parse(readFileSync(join(hostAskDirectoryV1(dir),"7.json"),"utf8")))).toBe(true);
 for(const broken of[{...good,version:2},{...good,pid:0},{...good,key:""},{...good,needMegabytes:-1},{...good,alone:"yes"},{...good,extra:1},{...good,heartbeatMilliseconds:0}])expect(validate(broken)).toBe(false);
});

test("a writer publishes, keeps the heartbeat only when due, keeps since while the claim stays, and withdraws",()=>{
 const dir=temp();let now=1000;const writer=createHostAskV1({directory:dir,pid:11,now:()=>now}),file=join(hostAskDirectoryV1(dir),"11.json");
 writer.set({key:"a",needMegabytes:3000,alone:false});const first=JSON.parse(readFileSync(file,"utf8"));
 now+=P.heartbeatMilliseconds-1;writer.set({key:"a",needMegabytes:3000,alone:false});expect(JSON.parse(readFileSync(file,"utf8")).updatedMs,"not rewritten before the beat").toBe(first.updatedMs);
 now+=1;writer.set({key:"a",needMegabytes:3000,alone:false});const beat=JSON.parse(readFileSync(file,"utf8"));expect(beat.updatedMs).toBe(now);expect(beat.sinceMs).toBe(first.sinceMs);
 writer.set({key:"b",needMegabytes:500,alone:true});expect(JSON.parse(readFileSync(file,"utf8"))).toMatchObject({key:"b",alone:true,sinceMs:now});
 writer.clear();expect(existsSync(file)).toBe(false);
});

test("a stale, dead, misshapen or oversized ask counts for nothing, and live asks sum into one claim",()=>{
 const dir=temp(),now=5_000_000,asks=hostAskDirectoryV1(dir);mkdirSync(asks,{recursive:true});
 const row=(pid:number,over:object={})=>({version:1,pid,key:"k"+pid,needMegabytes:1000,alone:false,sinceMs:now-10,updatedMs:now-10,heartbeatMilliseconds:1000,...over});
 writeFileSync(join(asks,"1.json"),JSON.stringify(row(1)));
 writeFileSync(join(asks,"2.json"),JSON.stringify(row(2,{needMegabytes:2500,alone:true})));
 writeFileSync(join(asks,"3.json"),JSON.stringify(row(3,{updatedMs:now-1000*P.missedBeats-1})));
 writeFileSync(join(asks,"4.json"),"{not json");writeFileSync(join(asks,"5.json"),JSON.stringify({...row(5),needMegabytes:"many"}));
 writeFileSync(join(asks,"6.json"),JSON.stringify(row(6,{key:"x".repeat(P.maximumFileBytes)})));writeFileSync(join(asks,"note.txt"),"x");
 const live=readHostAsksV1(dir,now,pid=>pid!==2||true);expect(live.map(ask=>ask.pid).sort()).toEqual([1,2]);
 expect(hostAskClaimV1(live)).toEqual({megabytes:3500,alone:true});
 expect(readHostAsksV1(dir,now,pid=>pid===1).map(ask=>ask.pid),"a dead process holds nothing").toEqual([1]);
 expect(hostAskClaimV1([])).toBeUndefined();
 expect(hostAskLiveV1(row(1) as never,now+1000*P.missedBeats-10,alive)).toBe(true);expect(hostAskLiveV1(row(1) as never,now+1000*P.missedBeats-9,alive)).toBe(false);
 expect(readHostAsksV1(join(dir,"missing"),now,alive)).toEqual([]);
});

test("a writer into an unusable directory never throws",()=>{
 const dir=temp();writeFileSync(join(dir,"asks"),"a file where the directory should be");
 const writer=createHostAskV1({directory:dir,pid:3});expect(()=>{writer.set({key:"a",needMegabytes:1,alone:false});writer.clear();}).not.toThrow();
});

test("an ask of this process carries its creation time; an ask written before startMs is judged by its pid; a reused pid (another creation time) is dead",()=>{
 const dir=temp(),writer=createHostAskV1({directory:dir,now:()=>Date.now()});writer.set({key:"owner-s",needMegabytes:1,alone:false});
 const written=JSON.parse(readFileSync(join(hostAskDirectoryV1(dir),`${process.pid}.json`),"utf8")) as {pid:number;startMs?:number};
 expect(written.startMs).toBe(ownProcessIdentityV1().startMs);
 expect(new Ajv({strict:true}).compile({...schema.definitions.Ask,definitions:undefined})(written)).toBe(true);
 expect(readHostAsksV1(dir).map(ask=>ask.pid)).toEqual([process.pid]);
 const old={...written};delete old.startMs;
 writeFileSync(join(hostAskDirectoryV1(dir),`${process.pid}.json`),JSON.stringify(old));
 expect(readHostAsksV1(dir).map(ask=>ask.pid)).toEqual([process.pid]);
 writeFileSync(join(hostAskDirectoryV1(dir),`${process.pid}.json`),JSON.stringify({...written,startMs:ownProcessIdentityV1().startMs-3_600_000}));
 expect(readHostAsksV1(dir)).toEqual([]);
});

test("the ask files of dead processes and of stale heartbeats are removed when the asks are read, live and misshapen ones stay",()=>{
 const dir=temp(),now=9_000_000,asks=hostAskDirectoryV1(dir);mkdirSync(asks,{recursive:true});
 const row=(pid:number,over:object={})=>({version:1,pid,key:"k"+pid,needMegabytes:1000,alone:true,sinceMs:now-10,updatedMs:now-10,heartbeatMilliseconds:1000,...over});
 writeFileSync(join(asks,"1.json"),JSON.stringify(row(1)));
 writeFileSync(join(asks,"2.json"),JSON.stringify(row(2)));
 writeFileSync(join(asks,"3.json"),JSON.stringify(row(3,{updatedMs:now-1000*P.missedBeats-1})));
 writeFileSync(join(asks,"4.json"),"{not json");
 expect(readHostAsksV1(dir,now,pid=>pid!==2).map(ask=>ask.pid)).toEqual([1]);
 expect(existsSync(join(asks,"1.json"))).toBe(true);
 expect(existsSync(join(asks,"2.json")),"dead process").toBe(false);
 expect(existsSync(join(asks,"3.json")),"stale heartbeat").toBe(false);
 expect(existsSync(join(asks,"4.json")),"a misshapen file is not ours to judge").toBe(true);
 expect(hostAskClaimV1(readHostAsksV1(dir,now,alive))).toEqual({megabytes:1000,alone:true});
});

test("worker capacity only uses bounded owner records at an observed heartbeat",()=>{
 const db=new Database(":memory:"),now=5_000_000;
 try{
  for(const sample of publicationCases){
   const directory=temp(),folder=hostAskDirectoryV1(directory);
   mkdirSync(folder);
   const path=join(folder,sample.file);
   const message={version:1,pid:sample.pid,key:sample.utf8Padding?"界".repeat(sample.utf8Padding):"owner",
    needMegabytes:1000,alone:true,sinceMs:now-5000,updatedMs:now-sample.age,heartbeatMilliseconds:P.heartbeatMilliseconds};
   const wire=Buffer.from(JSON.stringify(message));
   writeFileSync(path,wire);
   const checked=db.query("select length(?1)<=?2 and ?3=(?4||'.json') and ?5 between 0 and ?6 as accepted")
    .get(wire,P.maximumFileBytes,sample.file,sample.pid,sample.age,P.heartbeatMilliseconds*P.missedBeats) as {accepted:number};
   expect(Boolean(checked.accepted),sample.name).toBe(sample.expected);
   expect(readHostAsksV1(directory,now,alive).map(row=>row.pid),sample.name).toEqual(sample.expected?[sample.pid]:[]);
   if(sample.age<0||sample.file!==`${sample.pid}.json`||sample.utf8Padding)expect(readFileSync(path)).toEqual(wire);
  }
 }finally{db.close();}
});

test("stale claim cleanup preserves a writer's replacement from the liveness check",()=>{
 const directory=temp(),now=5_000_000,folder=hostAskDirectoryV1(directory),path=join(folder,"7.json");
 mkdirSync(folder);
 const row={version:1,pid:7,key:"old",needMegabytes:1000,alone:true,sinceMs:now-100,updatedMs:now-10,heartbeatMilliseconds:1000};
 writeFileSync(path,JSON.stringify(row));
 const newer=JSON.stringify({...row,key:"new",updatedMs:now});
 expect(readHostAsksV1(directory,now,()=>{
  const staged=path+".stage";
  writeFileSync(staged,newer);
  renameSync(staged,path);
  return false;
 })).toEqual([]);
 expect(readFileSync(path,"utf8")).toBe(newer);
 expect(readHostAsksV1(directory,now,alive).map(ask=>ask.key)).toEqual(["new"]);
});
