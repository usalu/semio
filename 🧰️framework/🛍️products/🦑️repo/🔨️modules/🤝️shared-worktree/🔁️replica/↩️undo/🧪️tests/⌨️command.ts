import {afterAll,expect,test} from "bun:test";
import {existsSync,mkdirSync,mkdtempSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {writeHealthV1} from "../../../🛡️resilience/🟦️.ts";
import {runReplicaCommandV1} from "../../⌨️command/🟦️.ts";
import {closeReplicaV1,openReplicaV1,publishOnceV1,seedV1} from "../../🟦️.ts";
import {DELETE_BREAKER_POLICY_V1} from "../../🧯️delete-breaker/🟦️.ts";
import {deleteFindingsV1,liftPublishPauseV1} from "../../🧯️delete-breaker/🔗️replica/🟦️.ts";
import {readDeleteIntentsV1} from "../../🧯️delete-breaker/🗑️ledger/🟦️.ts";

const scratch:string[]=[],temp=(label:string):string=>{const path=mkdtempSync(join(tmpdir(),`replica-undo-command-${label}-`));scratch.push(path);return path;};
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});

async function run(args:readonly string[],worktree:string):Promise<Readonly<{lines:string[];code:number;out:string[]}>>{
 const lines:string[]=[],out:string[]=[],result=await runReplicaCommandV1(args,{root:worktree,environment:{},signal:new AbortController().signal,write:line=>{out.push(line);},notice:line=>{lines.push(line);}});
 return {lines,code:result.exitCode,out};
}

test("`undo --origin --since --dry-run` counts and `undo` restores the deletes of the origin from the store, in the language asked",async()=>{
 const store=temp("store"),a={worktree:temp("a"),storeRoot:store,originId:"a",groupId:"g1",pollMilliseconds:10,scanSeconds:900,debounceMilliseconds:5,persistMilliseconds:0};
 await seedV1(a);
 const replica=await openReplicaV1(a);
 try{
  for(const name of ["x/one.txt","x/two.txt","three.txt","keep.txt"]){const file=join(a.worktree,...name.split("/"));mkdirSync(dirname(file),{recursive:true});writeFileSync(file,`content of ${name}`);}
  await publishOnceV1(replica);
  rmSync(join(a.worktree,"x"),{recursive:true,force:true});rmSync(join(a.worktree,"three.txt"));
  expect((await publishOnceV1(replica)).deleted).toBe(3);
  const base=["--worktree",a.worktree,"--store",store,"--origin","a","--since","2020-01-01T00:00:00Z"];
  const dry=await run(["undo",...base,"--dry-run","--json","--language","en"],a.worktree);
  expect(dry.code).toBe(0);
  expect(JSON.parse(dry.out[0]!)).toMatchObject({dryRun:true,candidates:3,restored:3});
  expect(dry.lines.join("\n")).toContain("Dry run");
  expect(existsSync(join(a.worktree,"three.txt"))).toBe(false);
  const done=await run(["undo",...base,"--language","de"],a.worktree);
  expect(done.code).toBe(0);
  expect(done.lines.join("\n")).toContain("wiederhergestellt");
  expect(readFileSync(join(a.worktree,"x","two.txt"),"utf8")).toBe("content of x/two.txt");
  expect((await run(["undo",...base,"--language","en"],a.worktree)).lines.join("\n")).toContain("3 already present");
  expect((await run(["undo","--worktree",a.worktree,"--store",store,"--since","1"],a.worktree)).code).toBe(1);
  await expect(run(["undo",...base.slice(0,6),"--since","not-a-time"],a.worktree)).rejects.toThrow();
 }finally{await closeReplicaV1(replica);}
},120_000);

test("`confirm` reads the finding of the health record, shows it in both languages and leaves the answer the daemon takes",async()=>{
 const store=temp("store"),a={worktree:temp("a"),storeRoot:store,originId:"a",groupId:"g1",pollMilliseconds:10,scanSeconds:900,debounceMilliseconds:5,persistMilliseconds:0};
 await seedV1(a);
 const replica=await openReplicaV1(a);
 try{
  expect((await run(["confirm","--worktree",a.worktree],a.worktree)).code).toBe(1);
  const count=DELETE_BREAKER_POLICY_V1.maximumDeletes+5;
  for(let index=0;index<count;index++){const file=join(a.worktree,"bulk",`${index}.txt`);mkdirSync(dirname(file),{recursive:true});writeFileSync(file,String(index));}
  for(let index=0;index<30;index++)writeFileSync(join(a.worktree,`keep${index}.txt`),String(index));
  await publishOnceV1(replica);
  rmSync(join(a.worktree,"bulk"),{recursive:true,force:true});
  await publishOnceV1(replica);
  await writeHealthV1(a.worktree,{version:1,wallMs:Date.now(),pid:process.pid,code:"0".repeat(64),store:"ok",storeSinceMs:0,pending:null,failures:[],trust:{scope:"shared-source",verifiedMs:null,lostMs:null,lostKind:null},findings:deleteFindingsV1(replica)});
  expect((await run(["confirm","--discard","--worktree",a.worktree],a.worktree)).code).toBe(1);
  const answered=await run(["confirm","--worktree",a.worktree],a.worktree);
  expect(answered.code).toBe(0);
  expect(answered.lines.join("\n")).toContain("Veröffentlichung");expect(answered.lines.join("\n")).toContain("Publication");
  expect(await liftPublishPauseV1(replica)).toBe(true);
  expect((await publishOnceV1(replica)).deleted).toBe(count);
 }finally{await closeReplicaV1(replica);}
},120_000);

test("`intend --revert --path` declares a revert intent in the store, in the language asked, and refuses a missing or unusable path",async()=>{
 const store=temp("store"),a={worktree:temp("a"),storeRoot:store,originId:"a",groupId:"g1",pollMilliseconds:10,scanSeconds:900,debounceMilliseconds:5,persistMilliseconds:0};
 await seedV1(a);
 const base=["--worktree",a.worktree,"--store",store];
 const noted=await run(["intend",...base,"--revert","--path","./x/one.txt","--reason","restore the owner content","--agent","lane-fv","--language","de"],a.worktree);
 expect(noted.code).toBe(0);expect(noted.lines.join("\n")).toContain("Rückkehr-Absicht");
 expect(await readDeleteIntentsV1(store,"a",Date.now())).toMatchObject([{origin:"a",prefix:"x/one.txt",maximum:1,kind:"revert",agent:"lane-fv"}]);
 for(const bad of [["--revert"],["--revert","--path","../x"],["--revert","--path","/abs"],["--revert","--path","x","--max","0"]])expect((await run(["intend",...base,...bad],a.worktree)).code).toBe(1);
},120_000);

test("`intend` declares a delete in the store, `restore` lists the batches and brings a path or a batch back, in the language asked, and both refuse what they cannot do",async()=>{
 const store=temp("store"),a={worktree:temp("a"),storeRoot:store,originId:"a",groupId:"g1",pollMilliseconds:10,scanSeconds:900,debounceMilliseconds:5,persistMilliseconds:0};
 await seedV1(a);
 const replica=await openReplicaV1(a);
 try{
  const base=["--worktree",a.worktree,"--store",store];
  expect((await run(["restore",...base,"--language","en"],a.worktree)).lines.join("\n")).toContain("No delete batch");
  for(const name of ["x/one.txt","x/two.txt","keep.txt"]){const file=join(a.worktree,...name.split("/"));mkdirSync(dirname(file),{recursive:true});writeFileSync(file,`content of ${name}`);}
  for(let index=0;index<60;index++)writeFileSync(join(a.worktree,`pad${index}.txt`),`${index}`);
  await publishOnceV1(replica);
  const noted=await run(["intend",...base,"--prefix","./x/","--max","5","--minutes","10","--reason","tidy","--agent","lane-db","--language","de"],a.worktree);
  expect(noted.code).toBe(0);expect(noted.lines.join("\n")).toContain("Absicht");
  expect(await readDeleteIntentsV1(store,"a",Date.now())).toMatchObject([{origin:"a",prefix:"x",maximum:5,reason:"tidy",agent:"lane-db"}]);
  for(const bad of [["--prefix","../x","--max","5"],["--prefix","/abs","--max","5"],["--prefix","x","--max","0"],["--prefix","x","--max","5","--minutes","241"],["--max","5"]])expect((await run(["intend",...base,...bad],a.worktree)).code).toBe(1);
  rmSync(join(a.worktree,"x"),{recursive:true,force:true});
  await new Promise(done=>setTimeout(done,1100));
  expect((await publishOnceV1(replica)).deleted).toBe(2);
  const listed=await run(["restore",...base,"--json","--language","en"],a.worktree);
  expect(listed.code).toBe(0);
  const [row]=JSON.parse(listed.out[0]!) as {id:string;count:number;intent:string;process:string}[];
  expect(row).toMatchObject({count:2,origin:"a",reason:"intent",process:"lane-db",note:"tidy",pid:process.pid});
  expect(listed.lines.join("\n")).toContain("2 deletes by a on ");
  expect(listed.lines.join("\n")).toContain("reason intent, process lane-db");
  expect((await run(["restore",...base,"--audit","--language","en"],a.worktree)).lines.join("\n")).toContain("no decision yet");
  expect((await run(["restore",...base,"--path","x","--batch",row!.id],a.worktree)).code).toBe(1);
  const dry=await run(["restore",...base,"--path","x/one.txt","--dry-run","--json","--language","en"],a.worktree);
  expect(JSON.parse(dry.out[0]!)).toMatchObject({dryRun:true,candidates:1,restored:1});
  expect(existsSync(join(a.worktree,"x","one.txt"))).toBe(false);
  expect((await run(["restore",...base,"--batch",row!.id,"--language","de"],a.worktree)).lines.join("\n")).toContain("wiederhergestellt");
  expect(readFileSync(join(a.worktree,"x","two.txt"),"utf8")).toBe("content of x/two.txt");
  expect((await run(["restore",...base,"--path","nothing"],a.worktree)).code).toBe(1);
 }finally{await closeReplicaV1(replica);}
},120_000);
