import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {existsSync,readFileSync} from "node:fs";
import {dirname,join,resolve} from "node:path";

const root=process.cwd(),generated=join(import.meta.dirname,"🗑️generated"),entries=new Map<string,string>();
const hash=(bytes:Uint8Array)=>createHash("sha256").update(bytes).digest("hex");
function read(id:string,expected:string){
 const stage=join(generated,id),manifest=readFileSync(join(stage,"stage.json"));
 assert.equal(hash(manifest),expected);
 const {bases,blobs}=JSON.parse(manifest.toString()) as {bases:Record<string,string|null>;blobs:Record<string,string>};
 for(const [path,digest] of Object.entries(blobs)){
  const name=resolve(root,path),previous=entries.get(name);
  const bytes=readFileSync(join(stage,"blob",digest));
  if(previous!==undefined)assert.equal(hash(Buffer.from(previous)),bases[path],name);
  else{
   const live=existsSync(name)?hash(readFileSync(name)):null;
   if(id!=="pw"||live===bases[path])assert.equal(live,bases[path],name);
   else assert.equal(hash(readFileSync(join(stage,"base",bases[path]!))),bases[path],name);
  }
  assert.equal(hash(bytes),digest,name);
  entries.set(name,bytes.toString());
 }
}
read("pw","f9b517e43106908f19290ef06239f2eeb82bfeb54ff97e92fb27f3e6ee465556");
read("q3","fb83cdd4ba34bd376c882a9e4e219ccd911d941fbf93f6d531b7c638bb69a8d0");
Bun.plugin({name:"exact-compact-actor-retirement",setup(builder){
 builder.onResolve({filter:/^\./},args=>{
  const target=resolve(dirname(args.importer),args.path);
  if(entries.has(target)&&!existsSync(target))return {path:target,namespace:"actor-retirement"};
 });
 builder.onResolve({filter:/^\./,namespace:"actor-retirement"},args=>{
  const importer=args.importer.replace(/^actor-retirement:/u,"");
  const target=resolve(dirname(importer),args.path);
  if(existsSync(target))return {path:target,namespace:"file"};
  if(entries.has(target))return {path:target,namespace:"actor-retirement"};
 });
 const filter=new RegExp("^(?:"+[...entries.keys()].map(path=>path.replace(/[.*+?^${}()|[\]\\]/g,"\\$&")).join("|")+")$","u");
 const load=({path}:{path:string})=>{
  const contents=entries.get(path);
  assert(contents!==undefined,path);
  if(path.endsWith(".json"))return {loader:"object" as const,exports:{default:JSON.parse(contents)}};
  if(path.endsWith("/opening-retirement.test.ts")){
   const fixturePath=resolve(dirname(path),"opening-retirement.json"),fixture=entries.get(fixturePath);
   assert(fixture);
   const mapped=contents.replace('import fixture from "./opening-retirement.json";',"const fixture="+fixture.trim()+";")
    .replace(/from "(\.{1,2}\/[^"]+)"/gu,(_reference,specifier:string)=>"from "+JSON.stringify(resolve(dirname(path),specifier)))
    .replace(/from "(@semio-tech\/[^"]+)"/gu,(_reference,specifier:string)=>"from "+JSON.stringify(Bun.resolveSync(specifier,dirname(path))));
   return {contents:mapped,loader:"ts" as const};
  }
  return {contents,loader:"ts" as const};
 };
 builder.onLoad({filter},load);
 builder.onLoad({filter:/.*/,namespace:"actor-retirement"},load);
}});
