import {afterAll,expect,test} from "bun:test";
import {createHash} from "node:crypto";
import {chmodSync,lstatSync,mkdirSync,mkdtempSync,readFileSync,readdirSync,readlinkSync,rmSync,symlinkSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {compileJsonSchemaSubset} from "../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import {appendEventsV1,blobPathV1,formatHlcV1,type FleetEventV1} from "../../../📒️journal/🟦️.ts";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import fixture from "./🔣️.json" with {type:"json"};
import {undoDeletesV1,undoTextV1,type UndoProgressV1} from "../🟦️.ts";

type Row=(typeof fixture.cases)[number];
type Tree=Record<string,{file:string;executable:boolean}|{link:string}>;
const scratch:string[]=[],temp=(label:string):string=>{const path=mkdtempSync(join(tmpdir(),`replica-undo-${label}-`));scratch.push(path);return path;};
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});
const sha=(text:string):string=>createHash("sha256").update(text).digest("hex");

async function build(row:Row):Promise<Readonly<{store:string;worktree:string}>>{
 const store=temp("store"),worktree=temp("tree");
 const resolve=(base:string|null|undefined):string|null=>{
  if(base===null||base===undefined)return null;
  const [mode,name]=base.split(":") as [string,string],text=row.blobs[name as keyof typeof row.blobs] as string,digest=sha(text);
  if(mode==="blob"||mode==="corrupt"){
   const file=blobPathV1(store,digest);mkdirSync(dirname(file),{recursive:true});
   writeFileSync(file,mode==="blob"?text:`corrupt!${text}`);
  }
  return digest;
 };
 const byOrigin=new Map<string,FleetEventV1[]>();
 for(const item of row.events as readonly Record<string,unknown>[]){
  const origin=item.origin as string,hlc=formatHlcV1({ms:item.ms as number,counter:item.counter as number},origin),path=item.path as string;
  const event:FleetEventV1=item.operation==="put"
   ?{version:1,hlc,operation:"put",path,sha256:sha(item.content as string),bytes:(item.content as string).length,executable:false,kind:"file",base:null}
   :{version:1,hlc,operation:"delete",path,...item.kind===undefined?{}:{kind:item.kind as "file"|"link"},...item.executable===undefined?{}:{executable:item.executable as boolean},...item.target===undefined?{}:{target:item.target as string},base:resolve(item.base as string|null|undefined)};
  byOrigin.set(origin,[...byOrigin.get(origin)??[],event]);
 }
 for(const [origin,events] of byOrigin)await appendEventsV1(store,origin,events);
 for(const [path,entry] of Object.entries(row.before as Tree)){
  const file=join(worktree,...path.split("/"));mkdirSync(dirname(file),{recursive:true});
  if("link" in entry)symlinkSync(entry.link,file);else{writeFileSync(file,entry.file);chmodSync(file,entry.executable?0o755:0o644);}
 }
 return {store,worktree};
}

function treeOf(root:string,directory:string=root,found:Tree={}):Tree{
 for(const name of readdirSync(directory).sort()){
  const file=join(directory,name),info=lstatSync(file),path=file.slice(root.length+1).split("/").join("/");
  if(info.isSymbolicLink())found[path]={link:readlinkSync(file)};
  else if(info.isDirectory())treeOf(root,file,found);
  else found[path]={file:readFileSync(file,"utf8"),executable:(info.mode&0o100)!==0};
 }
 return found;
}

test("the fixture is closed against the schema",()=>{
 expect(compileJsonSchemaSubset({$ref:"#/definitions/Fixture"},schema).validate(fixture)).toEqual([]);
});

for(const row of fixture.cases)test(row.name,async()=>{
 const {store,worktree}=await build(row);
 const report=await undoDeletesV1(store,worktree,row.request);
 expect(report).toEqual(row.report as never);
 expect(treeOf(worktree)).toEqual(row.after as never);
});

test("a cancelled undo keeps what it restored and a second run finishes it without touching it again",async()=>{
 const count=300,S=1788000000000,events=Array.from({length:count},(_,index)=>({origin:"g1-m06",ms:S+index,counter:index,operation:"delete",path:`bulk/${String(index).padStart(4,"0")}.txt`,kind:"file",executable:false,base:"blob:a"}));
 const row={name:"bulk",request:{origin:"g1-m06",sinceMs:S,untilMs:S+count,dryRun:false},blobs:{a:"alpha"},events,before:{},after:{},report:{}} as unknown as Row;
 const {store,worktree}=await build(row),controller=new AbortController();
 const progress:UndoProgressV1=(stage,done)=>{if(stage==="restore"&&done>=256)controller.abort();};
 const first=await undoDeletesV1(store,worktree,row.request,{signal:controller.signal,progress});
 expect(first.cancelled).toBe(true);
 expect(first.restored).toBeGreaterThanOrEqual(255);expect(first.restored).toBeLessThan(count);
 expect(Object.keys(treeOf(worktree)).length).toBe(first.restored);
 const second=await undoDeletesV1(store,worktree,row.request);
 expect(second).toMatchObject({cancelled:false,candidates:count,present:first.restored,restored:count-first.restored});
 expect(Object.keys(treeOf(worktree)).length).toBe(count);
});

test("every message exists in both languages",()=>{
 for(const key of ["undo.cancelled","undo.window","undo.mode.dry","undo.mode.apply"])for(const language of ["en","de"] as const)expect(undoTextV1(language,key).length).toBeGreaterThan(5);
});
