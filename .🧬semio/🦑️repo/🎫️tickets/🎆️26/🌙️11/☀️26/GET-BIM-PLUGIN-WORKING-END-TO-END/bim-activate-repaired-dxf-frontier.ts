import assert from "node:assert/strict";
import { lstat, readFile, writeFile } from "node:fs/promises";
import { join } from "node:path";

const folder=import.meta.dirname,output=join(folder,"🗑️generated"),runs=join(process.cwd(),".cache","f","runs");
const reportPin="63bc94f44fbc4bfd00362ec7bbbe5a543ea514594992e1daf962565fa567035a";
const rootSelected="1c997d5584cae6b1dba4ab624fbbd070bc60ff55de9c256c044de04dbc0a70ce";
const previousReview="38d87b46035973542d38d176f89002d425bda2b65c4bc69f1dbeeca60bcde91c";
const repairedReview="8d49f639285a13c134167636b8a4c18140d7eb930e1c34d44ad966adeb070c73";
const repairedName="bim-dxf-cargo-layer-review-1739-repaired-8d49f639285a13c13416.json";
const previousSelector="923268659d101c08035c850292b833f0aec0b71e12b722198003a90993db8c52";
const previousLauncher="83c815141b0f9e519b069e97b3c83c39a4ac883edc4982632cf48b599db4989a";
const previousWatch="92560dd9a806f86d08e410ddd74953af77cde11e68aae9daebe2efe4e30dfbfc";
const previousDirect="f3e6bd961f6855892aaa7765a17ee8c2339519170a3c73699d025e9991dbffca";
const sha=(body:string|Uint8Array)=>Bun.SHA256.hash(body,"hex");

async function checked(path:string,pin:string){
  assert.ok((await lstat(path)).isFile(),"Expected a physical release input");
  const body=await readFile(path,"utf8");
  assert.equal(sha(body),pin,"Changed release input "+path);
  return body;
}

function replace(body:string,before:string,after:string){
  assert.equal(body.split(before).length,2,"Unexpected approved source token: "+before);
  return body.replace(before,after);
}

async function absent(path:string){
  try{await lstat(path);return false;}
  catch(error){if((error as NodeJS.ErrnoException).code==="ENOENT")return true;throw error;}
}

function dead(pid:number){
  try{process.kill(pid,0);}
  catch(error){if((error as NodeJS.ErrnoException).code==="ESRCH")return;}
  throw Error("Incumbent process still exists: "+pid);
}

const [mode,provided,...extra]=process.argv.slice(2);
assert.ok((mode==="--inspect"||mode==="--activate")&&provided===repairedReview&&!extra.length,
  "Provide --inspect or --activate and the exact repaired DXF review SHA-256");
await checked(join(output,"bim-release-selection-r09.json"),rootSelected);
await checked(join(folder,"bim-candidate-source-run.ts"),"d0d58902896b393bcaffd5acc85fef2f0276619b9ae5b966c7770d945c59e0ac");
const repair=JSON.parse(await checked(join(output,repairedName),repairedReview));
assert.equal(repair.changes.length,24);
const added=repair.changes.at(-1);
assert.ok(added.path.endsWith("🏢️model/Cargo.toml")&&added.source==="object");
await checked(join(output,"sheet-objects",added.after),added.after);
const selectorPath=join(folder,"bim-release-successor.ts"),launcherPath=join(folder,"bim-ifc-successor-handoff.ts");
const watcherPath=join(folder,"bim-ifc-successor-watch.ts"),directPath=join(folder,"bim-ifc-direct-continuation.ts");
const testPath=join(folder,"bim-ifc-direct-continuation.test.ts");
const selector=replace(replace(await checked(selectorPath,previousSelector),
  'join(folder, "bim-dxf-cargo-layer-review-1739.json")','join(root, "'+repairedName+'")'),previousReview,repairedReview);
const selectorPin=sha(selector);
const launcher=replace(await checked(launcherPath,previousLauncher),previousSelector,selectorPin);
const launcherPin=sha(launcher);
const watch=replace(await checked(watcherPath,previousWatch),previousLauncher,launcherPin);
const direct=replace(replace(await checked(directPath,previousDirect),previousSelector,selectorPin),previousLauncher,launcherPin);
const test=replace(await readFile(testPath,"utf8"),previousLauncher,launcherPin);

if(mode==="--activate"){
  for(const [id,pid,code] of [["20270101T045909792Z-88579-e77rvy",88579,1],
    ["20270101T105841690Z-38413-ips8zy",38413,130],["20270101T105903913Z-38896-jiv6v3",38896,1]] as const){
    const row=JSON.parse(await readFile(join(runs,id,"run.json"),"utf8"));
    assert.ok(row.id===id&&row.pid===pid&&row.state==="failed"&&row.exitCode===code,"Expected exact terminal incumbent run: "+id);
    dead(pid);
  }
  for(const pid of [88586,88587,17648,17651,17652,38901,38904])dead(pid);
  for(const name of ["bim-lock-continuation-owner","bim-ifc-successor-watch-owner",
    "bim-candidate-source-1739.json","bim-candidate-source-mounted-dxf.json","bim-candidate-source-dxf-inflate.json",
    "bim-candidate-source-ifc-preview.json","bim-candidate-source-release.json","bim-candidate-source-ifc-geometry-outline.json",
    "bim-candidate-source-ifc-geometry-release.json"]){
    assert.ok(await absent(join(output,name)),"Retired chain holds custody or has an output: "+name);
  }
  await checked(join(output,"bim-candidate-source-1625.json"),"94fd55203bb1c7acbb3e9765b14ca96e283ca29e80ecb6a8e376003f504ecf01");
  const writes=[[selectorPath,selector],[launcherPath,launcher],[watcherPath,watch],[directPath,direct],[testPath,test]] as const;
  const previous=await Promise.all(writes.map(([path])=>readFile(path)));
  const touched:number[]=[];
  try{
    for(const [index,[path,body]] of writes.entries()){
      touched.push(index);
      await writeFile(path,body);
    }
    for(const [path,body] of writes)await checked(path,sha(body));
  }catch(error){
    for(const index of touched.reverse())await writeFile(writes[index]![0],previous[index]!);
    throw error;
  }
}
console.log(JSON.stringify({activated:mode==="--activate",reviewPin:repairedReview,reportPin,selectorPin,launcherPin,directPin:sha(direct)}));
