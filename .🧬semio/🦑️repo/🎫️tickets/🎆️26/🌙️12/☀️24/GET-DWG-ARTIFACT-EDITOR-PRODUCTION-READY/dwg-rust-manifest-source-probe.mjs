import assert from "node:assert/strict";
import { parse as independent } from "@iarna/toml";
import { dirname,join,resolve,relative } from "node:path";
const checkout=resolve(process.argv[2]??".");
const scope="✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🖊️dwg";
const root=join(checkout,scope);
const parsed=new Map(), failures=[];
let literal=0,inherited=0,entryPoints=0,aliases=0;
async function manifest(path){
  if(parsed.has(path))return parsed.get(path);
  const file=Bun.file(path);
  if(!await file.exists())return;
  const text=await file.text(),model=Bun.TOML.parse(text);
  assert.equal(JSON.stringify(independent(text)),JSON.stringify(model),path);
  parsed.set(path,model);
  return model;
}
const filename=p=>join(p,"Cargo.toml");
const declarations = group => ["dependencies","dev-dependencies","build-dependencies"].flatMap(kind=>Object.entries(group[kind]??{}).map(([name,value])=>({name,value,kind})));
const memberPaths=[...(await manifest(filename(root))).workspace.members];
const members=[...new Set(memberPaths.map(path=>resolve(root,path)))];
for(const current of members){
  const model=await manifest(filename(current));
  if(!model){failures.push({file:relative(checkout,filename(current)),issue:"workspace member missing"});continue;}
  const owner=model.package?.workspace?resolve(current,model.package.workspace):root;
  const own=await manifest(filename(owner));
  if(!own?.workspace){failures.push({file:relative(checkout,filename(current)),issue:"workspace manifest missing"});continue;}
  const from=relative(checkout,filename(current));
  for(const entry of [model.lib,...model.bin??[],...model.test??[],...model.example??[],...model.bench??[]]){
    if(entry?.path){
      entryPoints++;
      if(!await Bun.file(resolve(current,entry.path)).exists())failures.push({file:from,issue:"explicit entry missing",target:entry.path});
    }
  }
  for(const {name,value,kind} of [model,...Object.values(model.target??{})].flatMap(declarations)){
    if(typeof value==="string")continue;
    const external=value?.workspace===true;
    const source=external?own.workspace.dependencies?.[name]:value;
    if(external&&!source){failures.push({file:from,issue:"inherited dependency missing",name,kind});continue;}
    if(external)inherited++;
    if(!source?.path)continue;
    if(!external)literal++;
    const target=filename(resolve(external?owner:current,source.path));
    const dependency=await manifest(target);
    if(!dependency?.package)failures.push({file:from,issue:"path dependency not a Cargo package",kind,name,target:relative(checkout,target)});
    else {
      aliases++;
      const expected=source.package??name;
      if(expected!==dependency.package.name)failures.push({file:from,issue:"path dependency package mismatch",kind,name,expected,actual:dependency.package.name,target:relative(checkout,target)});
    }
  }
}
console.log(JSON.stringify({scope,members:members.length,ownAndDependencyManifests:parsed.size,literal,inherited,entryPoints,aliases,failures}));
if(failures.length)process.exitCode=1;