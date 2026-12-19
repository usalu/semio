/** 👥️ Contract with real processes: many processes that pin and release one partition store while another holds its write lock longer than a single SQLite busy wait never see `database is locked`; every pin is released.
 * @see ../../🔀️partition/📌️retention/🟦️.ts */
import {afterAll,expect,test} from "bun:test";
import {spawn} from "node:child_process";
import {mkdtempSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {fileURLToPath} from "node:url";
import {sealedEntryOfV1,sealedHashV1,sealedPolicyV1,writeSealedFileV1} from "../../🟦️.ts";
import {partitionGroupV1,withPartitionRootsV1} from "../../🔀️partition/📌️retention/🟦️.ts";

const hammer=fileURLToPath(new URL("./📌️hammer.ts",import.meta.url)),roots:string[]=[];
afterAll(()=>{for(const root of roots)rmSync(root,{recursive:true,force:true});});
const run=(role:string,root:string,group:string,count:number)=>{const child=spawn(process.execPath,[hammer,role,root,group,String(count)],{stdio:["ignore","pipe","pipe"]});let output="",errors="";child.stdout.on("data",data=>output+=data);child.stderr.on("data",data=>errors+=data);return{child,output:()=>output,done:new Promise<{code:number|null;output:string;errors:string}>(accept=>child.on("close",code=>accept({code,output,errors})))};};
test("pinning and releasing from many processes survives a writer that holds the store longer than one busy wait",async()=>{
 const root=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir(),"pair-hammer-")),policy={...sealedPolicyV1,quietMilliseconds:0,maximumBytes:1,keepPrevious:0};roots.push(root);
 const install=(name:string)=>{const entry=sealedEntryOfV1(root,name,policy),text=JSON.stringify({version:1,root,entry:name,files:[{label:"a"}]}),loader="loader",digest=sealedHashV1(text),loaderHash=sealedHashV1(loader),value={version:1 as const,entry:name,digest,loader:loaderHash,bytes:Buffer.byteLength(text),files:1,promotedAtMs:1,previous:[]};writeSealedFileV1(entry.snapshot(digest),text);writeSealedFileV1(entry.loader(loaderHash),loader);writeSealedFileV1(entry.receipt(digest),JSON.stringify({version:2,entry:name,digest,loader:loaderHash,createdAtMs:1,changes:{previous:null,added:1,removed:0,changed:0,paths:[]},validation:{syntaxFiles:1,syntaxMilliseconds:0,loadMilliseconds:0},tree:{files:[],directories:[],listings:[],absent:[]}}));writeSealedFileV1(entry.pointer,JSON.stringify(value));return value;};
 const group=JSON.stringify(partitionGroupV1(install("door"),[install("kernel")]));
 const seed=run("worker",root,group,1);expect((await seed.done).code).toBe(0);
 const hog=run("hog",root,group,6500);await new Promise<void>(accept=>{const poll=setInterval(()=>{if(hog.output().includes("held")){clearInterval(poll);accept();}},20);});
 const workers=Array.from({length:8},()=>run("worker",root,group,15)),results=await Promise.all(workers.map(worker=>worker.done));
 expect((await hog.done).code).toBe(0);
 for(const result of results){expect(result.errors).not.toMatch(/locked|busy/iu);expect(result.code).toBe(0);expect(JSON.parse(result.output.trim()).released).toBe(15);}
 expect(withPartitionRootsV1(root,policy,roots=>roots.length)).toBe(2);
},120000);
