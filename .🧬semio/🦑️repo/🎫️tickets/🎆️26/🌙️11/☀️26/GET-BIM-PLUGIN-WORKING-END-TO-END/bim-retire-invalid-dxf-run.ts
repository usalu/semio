import assert from "node:assert/strict";
import { readFile, lstat } from "node:fs/promises";
import { join } from "node:path";

const folder=import.meta.dirname,output=join(folder,"🗑️generated"),runs=join(process.cwd(),".cache","f","runs");
const incumbent="20270101T045909792Z-88579-e77rvy",cargo="20270101T105841690Z-38413-ips8zy",watch="20270101T105903913Z-38896-jiv6v3";
const planPin="9fa605d698c120e8c4b3bca8a341b4754daabec68575418aee9cdbae4d0c3b96";
const repairPin="8d49f639285a13c134167636b8a4c18140d7eb930e1c34d44ad966adeb070c73";
const pending=["bim-candidate-source-1739.json","bim-candidate-source-mounted-dxf.json",
  "bim-candidate-source-dxf-inflate.json","bim-candidate-source-ifc-preview.json","bim-candidate-source-release.json",
  "bim-candidate-source-ifc-geometry-outline.json","bim-candidate-source-ifc-geometry-release.json"];
const sha=(body:Uint8Array)=>Bun.SHA256.hash(body,"hex");

async function pinned(path:string,pin:string){
  assert.ok((await lstat(path)).isFile());
  const bytes=await readFile(path);
  assert.equal(sha(bytes),pin,"Changed verification input: "+path);
  return JSON.parse(bytes.toString("utf8"));
}

async function absent(path:string){
  try{await lstat(path);return false;}
  catch(error){if((error as NodeJS.ErrnoException).code==="ENOENT")return true;throw error;}
}

assert.deepEqual(process.argv.slice(2),["--retire-exact-waiter",planPin,repairPin]);
const plan=await pinned(join(output,"bim-dxf-repaired-plan-1798803954835.json"),planPin);
await pinned(join(output,"bim-dxf-cargo-layer-review-1739-repaired-8d49f639285a13c13416.json"),repairPin);
assert.ok(plan.review==="projected-repair"&&plan.affected===9&&plan.targets.length===9&&
  plan.targets.every((item:unknown)=>typeof item==="string"&&!item.includes("🀄️wfc/🗿️artifacts/🖼️bitmap")),"Unexpected repaired lock projection");
for(const filename of pending)assert.ok(await absent(join(output,filename)),"A source receipt already exists: "+filename);
const record=async(id:string,pid:number,fragment:string)=>{
  const raw=JSON.parse((await readFile(join(runs,id,"run.json"))).toString("utf8"));
  assert.ok(raw.id===id&&raw.state==="running"&&raw.pid===pid&&raw.command.includes(fragment),"Managed run identity changed: "+id);
  process.kill(pid,0);
};
await record(incumbent,88579,"bim-r09-approved-handoff.ts");
await record(watch,38896,"bim-ifc-successor-watch.ts");
await record(cargo,38413,"cargo -- update --workspace --manifest-path");
const log=(await readFile(join(runs,cargo,"output.log"),"utf8")).trim();
assert.equal(log,"[tools] cargo waits for machine capacity.","The exact Cargo waiter has left admission");
const owner=async(name:string,pid:number)=>{
  const value=JSON.parse(await readFile(join(output,name,"owner.json"),"utf8"));
  assert.equal(value.pid,pid,"Release owner changed");
  process.kill(pid,0);
};
await owner("bim-lock-continuation-owner",88586);
await owner("bim-ifc-successor-watch-owner",38901);
const ps=Bun.spawnSync(["ps","-Ao","pid=,ppid=,command="]);
assert.equal(ps.exitCode,0);
const tree=new Map(ps.stdout.toString().split("\n").flatMap(line=>{
  const match=/^\s*(\d+)\s+(\d+)\s+(.+)$/u.exec(line);
  return match?[[Number(match[1]),{parent:Number(match[2]),command:match[3]!}]]:[];
}));
assert.equal(tree.get(88586)?.parent,88579);
assert.equal(tree.get(17648)?.parent,88586);
assert.equal(tree.get(17651)?.parent,17648);
assert.equal(tree.get(38413)?.parent,17651);
assert.ok(tree.get(38413)?.command.includes("🀄️wfc/🗿️artifacts/🖼️bitmap/🏭️bridge"));
assert.ok(tree.get(17651)?.command.includes("bim-dxf-cargo-layer-review-1739.json"));
assert.ok(![...tree.values()].some(process=>process.parent===38413),"Cargo started a real child");
console.log(JSON.stringify({retiring:cargo,incumbent,watch,reason:"unresolvable reviewed DXF workspace alias"}));
process.kill(38413,"SIGTERM");
