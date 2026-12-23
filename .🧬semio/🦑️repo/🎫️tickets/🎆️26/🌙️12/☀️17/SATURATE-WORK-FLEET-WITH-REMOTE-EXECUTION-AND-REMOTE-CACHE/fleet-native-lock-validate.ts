import {readFileSync} from "node:fs";
import {pathToFileURL} from "node:url";
const [root,copy,report,library]=process.argv.slice(2) as [string,string,string,string];
const load=(base:string)=>import(pathToFileURL(base+"/"+library+"/🚧️limits/🔒️lock/🟦️.ts").href);
const old=await load(root),next=await load(copy);
const {stageLockWorkspacesV1}=await import(pathToFileURL(root+"/"+library+"/🚉️land/🎭️stage-run/🔒️lock/🫧️owners/🟦️.ts").href);
const rows=readFileSync(report,"utf8").trim().split("\n").map(line=>JSON.parse(line));
const listed=Bun.spawnSync(["find",".","-name","node_modules","-prune","-o","-name","target","-prune","-o","-name",".cache","-prune","-o","-name",".🧬semio","-prune","-o","-name","Cargo.toml","-print"],{cwd:root});
const manifests=listed.stdout.toString().trim().split("\n").map(path=>path.slice(2));
const workspaces=stageLockWorkspacesV1(root,manifests);
const parsed=new Map<string,unknown>(),toml=(source:string)=>parsed.get(source)??parsed.set(source,Bun.TOML.parse(source)).get(source);
const tally={old:{hit:0,miss:0,extra:0},next:{hit:0,miss:0,extra:0}},examples:string[]=[];
let judged=0;
for(const row of rows){
 const space=workspaces.get(row.directory);if(!space||row.exit)continue;judged++;
 for(const [name,module] of [["old",old],["next",next]] as const){
  const failing=module.lockCheckV1(root,space.members,{toml}).some((one:any)=>one.detail.lock===row.directory+"/Cargo.lock");
  if(failing&&row.changed)tally[name].hit++;else if(!failing&&row.changed){tally[name].miss++;if(name==="next"&&examples.length<6)examples.push("miss "+row.directory);}else if(failing){tally[name].extra++;if(name==="next"&&examples.length<12)examples.push("extra "+row.directory);}
 }
}
console.log(JSON.stringify({rows:rows.length,judged,cargoChanges:rows.filter(row=>row.changed).length,tally,examples},null,1));
