import {expect,test} from "bun:test";
import {join} from "node:path";
import {loadProductFunctionsSyncV1} from "../../../../../../../../🔨️modules/🏃️process/🧪️testing/🧩️extracted-function/🟦️.ts";
import vectors from "./🔣️.json" with {type:"json"};

test("sealed file publication removes its temporary file after a failed write or flush",()=>{
 const source=new URL("../../🟦️.ts",import.meta.url),python=Bun.which("python3")??Bun.which("python");
 expect(python).toBeTruthy();
 const oracle=Bun.spawnSync([python!,"-I",join(import.meta.dir,"🐍️.py"),join(import.meta.dir,"🔣️.json")]);
 expect(oracle.exitCode).toBe(0);
 expect(JSON.parse(oracle.stdout.toString())).toEqual(vectors);
 for(const vector of vectors){
  const fault=Object.assign(new Error("simulated device fault"),{code:"ENOSPC"}),files=new Set(["result"]),outcome={closed:false,published:false};
  const probe=(operation:string)=>{if(vector.failure===operation)throw fault;};
  let staged:string|undefined;
  const {writeSealedFileV1}=loadProductFunctionsSyncV1(source,["writeSealedFileV1"],{
   join,mkdirSync:()=>undefined,
   openSync:(path:string)=>{probe("open");staged=path;files.add(path);return 1;},
   writeSync:()=>{probe("write");return 1;},
   fsyncSync:()=>probe("flush"),closeSync:()=>{outcome.closed=true;},
   renameSync:(path:string)=>{probe("rename");files.delete(path);outcome.published=true;},
   rmSync:(path:string)=>files.delete(path),chmodSync:()=>undefined,noteRestartProgressV1:()=>undefined,
  }) as {writeSealedFileV1:(path:string,data:string)=>void};
  try{writeSealedFileV1("result","x");expect(vector.failure).toBe("");}
  catch(error){expect(error,vector.failure).toBe(fault);}
  expect(staged!==undefined&&files.has(staged),vector.failure).toBe(vector.temp);
  expect(outcome).toEqual({closed:vector.failure!=="open",published:vector.failure===""});
  expect(files.has("result")).toBe(true);
 }
});

test("retired sealed snapshot staging is collected only for its dead writer and unchanged file",async()=>{
 const vector=await Bun.file(new URL("./orphans.json",import.meta.url)).json() as {now:number;quietMilliseconds:number;rows:{id:string;pid:number;age:number;bytes:number;regular:boolean;links:number;alive:boolean;replaced:boolean;expected:boolean}[]};
 const directory="sealed",observed:string[]=[],reads=new Map<string,number>();
 const crafted=new Map(vector.rows.map(row=>[join(directory,row.id==="lookalike"?"alien.107.aa.tmp":"a".repeat(64)+".json."+row.pid+".aa.tmp"),row]));
 const {collectAbandonedSealedSnapshotsV1}=loadProductFunctionsSyncV1(new URL("../../📤️promotion/🟦️.ts",import.meta.url),["collectAbandonedSealedSnapshotsV1"],{
  join,readdirSync:()=>[...crafted.keys()].map(path=>path.slice(directory.length+1)),
  lstatSync:(path:string)=>{if(path===directory)return{isDirectory:()=>true};const row=crafted.get(path)!,n=(reads.get(path)??0)+1;reads.set(path,n);return{dev:1,ino:row.replaced&&n>1?2:1,mtimeMs:vector.now-row.age,size:row.bytes,nlink:row.links,isFile:()=>row.regular};},
  processAliveV1:(pid:number)=>vector.rows.find(row=>row.pid===pid)!.alive,
  unlinkSync:(path:string)=>{observed.push(crafted.get(path)!.id);},
 }) as {collectAbandonedSealedSnapshotsV1:(directory:string,now:number,quiet:number)=>{removed:number;bytes:number}};
 const expectNames=vector.rows.filter(row=>row.expected).map(row=>row.id),result=collectAbandonedSealedSnapshotsV1(directory,vector.now,vector.quietMilliseconds);
 expect(observed).toEqual(expectNames);
 expect(result).toEqual({removed:expectNames.length,bytes:vector.rows.filter(row=>row.expected).reduce((total,row)=>total+row.bytes,0)});
 const python=Bun.which("python3")??Bun.which("python");expect(python).toBeTruthy();
 const sql="import json,sqlite3,sys; v=json.load(open(sys.argv[1],encoding='utf-8')); q=\"SELECT json_extract(value, '$.id') FROM json_each(?) WHERE json_extract(value, '$.age') >= ? AND json_extract(value, '$.regular') AND json_extract(value, '$.links') = 1 AND NOT json_extract(value, '$.alive') AND NOT json_extract(value, '$.replaced') AND json_extract(value, '$.id') != 'lookalike'\"; print(json.dumps([r[0] for r in sqlite3.connect(':memory:').execute(q,(json.dumps(v['rows']),v['quietMilliseconds']))]))";
 const oracle=Bun.spawnSync([python!,"-I","-c",sql,join(import.meta.dir,"orphans.json")]);
 expect(oracle.exitCode).toBe(0);
 expect(JSON.parse(oracle.stdout.toString())).toEqual(observed);
});
