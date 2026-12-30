import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {existsSync,readFileSync} from "node:fs";
import {dirname,join,resolve} from "node:path";

const root=process.cwd(),generated=join(import.meta.dirname,"🗑️generated"),entries=new Map<string,string>();
const hash=(bytes:Uint8Array)=>createHash("sha256").update(bytes).digest("hex");
function read(id:string,inventorySha:string){
 const folder=join(generated,id),manifest=readFileSync(join(folder,"inventory.json"));
 assert.equal(hash(manifest),inventorySha);
 for(const row of JSON.parse(manifest.toString()).entries){
  const filename=resolve(root,row.path),bytes=readFileSync(join(folder,row.file));
  assert.equal(hash(bytes),row.after,filename);
  entries.set(filename,bytes.toString());
 }
}
read("core-steady","68fdf48ef18e3881dd10a3d9fd1bd2b2a8c3c4dbea14376b2eb8c4449305db2d");
read("opening-worker","c56b14d82c4c8c6e314336f848d08b9438fcb51c9449c2fdd8a9265a7c3e5931");
Bun.plugin({name:"exact-opening-retirement-candidate",setup(builder){
 builder.onResolve({filter:/^\./},args=>{
  const target=resolve(dirname(args.importer),args.path);
  if(entries.has(target)&&!existsSync(target))return {path:target,namespace:"exact-opening"};
 });
 const filter=new RegExp("^(?:"+[...entries.keys()].map(path=>path.replace(/[.*+?^${}()|[\]\\]/g,"\\$&")).join("|")+")$","u");
 const load=({path}:{path:string})=>{
  const contents=entries.get(path);
  assert(contents!==undefined,path);
  if(path.endsWith(".json"))return {loader:"object" as const,exports:{default:JSON.parse(contents)}};
  return {contents,loader:"ts" as const};
 };
 builder.onLoad({filter},load);
 builder.onLoad({filter:/.*/,namespace:"exact-opening"},load);
}});
