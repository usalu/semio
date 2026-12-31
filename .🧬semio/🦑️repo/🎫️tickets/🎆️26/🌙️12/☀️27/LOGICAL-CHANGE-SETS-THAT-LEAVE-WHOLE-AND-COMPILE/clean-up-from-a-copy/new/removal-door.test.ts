import {expect,test} from "bun:test";
import {readdirSync,readFileSync} from "node:fs";
import {join,relative,sep} from "node:path";
import {hostCapacityDirectoryV1} from "../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/📖️status/🟦️.ts";
import {copySkipsRemovalV1,guardMachineRemovalV1,machineRemovalRunV1} from "../🟦️.ts";
import fixture from "./🔣️.json" with {type:"json"};
import listing from "./📋️listed.json" with {type:"json"};
import guard from "../../🧱️scratch-checkout/🧪️tests/🔣️.json" with {type:"json"};

const library=join(import.meta.dirname,"../../../..");
const sources=(directory:string):string[]=>readdirSync(directory,{withFileTypes:true}).flatMap(entry=>entry.name==="🧪️tests"||entry.name==="node_modules"?[]:entry.isDirectory()?sources(join(directory,entry.name)):/(?<!\.test)\.(?:ts|mjs)$/u.test(entry.name)?[join(directory,entry.name)]:[]);
type OwnV1=Readonly<{file:string;class:string;sites:number;reason:string}>;
const violations=(files:Readonly<Record<string,string>>,door:readonly string[],gated:readonly string[],own:readonly OwnV1[]):string[]=>{
 const removes=new RegExp(fixture.removes,"u"),sites=(name:string)=>files[name]?.match(new RegExp(fixture.removes,"gu"))??[],listed=new Set([...door,...gated,...own.map(row=>row.file)]);
 return[
  ...Object.entries(files).filter(([name,text])=>removes.test(text)&&!listed.has(name)).map(([name])=>"unlisted: "+name),
  ...door.filter(name=>!/guardMachineRemovalV1\(|machineRemovalRunV1\(/u.test(files[name]??"")).map(name=>"no door: "+name),
  ...gated.filter(name=>sites(name).length===0).map(name=>"removes nothing: "+name),
  ...own.filter(row=>!(row.class in fixture.classes)||row.reason==="").map(row=>"no class or reason: "+row.file),
  ...own.filter(row=>sites(row.file).length!==row.sites).map(row=>"removals changed, classify again: "+row.file),
  ...own.filter(row=>row.class==="empty"&&sites(row.file).some(call=>!call.startsWith("rmdir"))).map(row=>"removes more than empty folders: "+row.file),
  ...own.filter(row=>row.class==="fixture"&&!row.file.includes("🧪️")).map(row=>"no test harness: "+row.file),
 ].sort();
};
const tree=():Record<string,string>=>Object.fromEntries(fixture.roots.flatMap(root=>sources(join(library,root))).map(file=>[relative(library,file).split(sep).join("/"),readFileSync(file,"utf8")]));
const framework=join(library,"../../../..");
const below=(directory:string,pattern:RegExp):string[]=>readdirSync(directory,{withFileTypes:true}).flatMap(entry=>["🧪️tests","tests","node_modules","🗑️generated","target","🔬️tests"].includes(entry.name)?[]:entry.isDirectory()?below(join(directory,entry.name),pattern):pattern.test(entry.name)?[join(directory,entry.name)]:[]);
const unlisted=(rule:Readonly<{removes:string;roots:readonly string[];files:readonly string[]}>,pattern:RegExp,read:(text:string)=>string):string[]=>{
 const removes=new RegExp(rule.removes,"u"),classified=new Set([...fixture.door,...fixture.gated,...fixture.own.map(row=>row.file)].map(name=>join(library,name)));
 const found=new Set(rule.roots.flatMap(root=>below(join(framework,root),pattern)).filter(file=>!classified.has(file)&&removes.test(read(readFileSync(file,"utf8")))).map(file=>relative(framework,file).split(sep).join("/")));
 return[...[...found].filter(name=>!rule.files.includes(name)).map(name=>"unlisted: "+name),...rule.files.filter(name=>!found.has(name)).map(name=>"removes nothing: "+name)].sort();
};

test("every file of a collector that deletes goes through the door or carries its class and reason",()=>{expect(violations(tree(),fixture.door,fixture.gated,fixture.own)).toEqual([]);});

test("the law turns red for a new remover, a door that was taken out and a removal nobody classified",()=>{
 const files={"a.ts":"await rm(path);","b.ts":"guardMachineRemovalV1(path,\"x\");await unlink(path);","c.ts":"const rm=1;","d.ts":"rmdirSync(path);rmSync(path);"};
 expect(violations(files,["b.ts"],[],[])).toEqual(["unlisted: a.ts","unlisted: d.ts"]);
 expect(violations({...files,"b.ts":"await unlink(path);"},["b.ts"],["c.ts"],[{file:"a.ts",class:"records",sites:2,reason:"r"},{file:"d.ts",class:"empty",sites:2,reason:""}])).toEqual(["no class or reason: d.ts","no door: b.ts","removals changed, classify again: a.ts","removes more than empty folders: d.ts","removes nothing: c.ts"]);
});

test("a new remover outside the classified roots is noticed in scripts",()=>{
 expect(unlisted(listing.scripts,/(?<!\.test)\.(?:ts|mjs)$/u,text=>text)).toEqual([]);
},120000);

test("no remover ignores the answer of the door",()=>{
 const ignored=(text:string):boolean=>text.split("\n").some(line=>/(?:^\s*|[;{}]\s*|=>\s*|try\{)guardMachineRemovalV1\(/u.test(line)&&!/^\s*(?:export )?function/u.test(line));
 expect(fixture.door.filter(name=>ignored(readFileSync(join(library,name),"utf8")))).toEqual([]);
 expect([ignored(" guardMachineRemovalV1(path);"),ignored(" x=1;guardMachineRemovalV1(path);"),ignored(" if(!guardMachineRemovalV1(path))continue;"),ignored(" const held=guardMachineRemovalV1(path);")]).toEqual([true,true,false,false]);
});

for(const row of guard.cases)test("the door for a target of the machine, "+row.name,()=>{
 const recorded:string[]=[],said:string[]=[],environment=Object.fromEntries(Object.entries(row.environment).map(([name,value])=>[name,(value as string).replace("{ledger}",hostCapacityDirectoryV1({},process.platform,guard.home))]));
 const facts={checkout:row.workspace,environment,temporary:guard.temporary,home:guard.home,write:(line:string)=>{said.push(line);},record:(_checkout:string,rows:readonly Readonly<{path:string;why:string;count?:number}>[])=>{recorded.push(...rows.map(item=>[item.path,item.why,item.count].filter(value=>value!==undefined).join(" ")));}};
 expect([guardMachineRemovalV1("/u/person/.l/thing","x",1,"old",facts),said.length,recorded]).toEqual(row.reason===null?[true,0,["/u/person/.l/thing old"]]:[false,1,[]]);
 expect(guardMachineRemovalV1("/private/tmp/own","x",1,"old",facts)).toBe(true);
});

for(const row of guard.cases)test("a mass removal is decided once and journalled in one line, "+row.name,()=>{
 const recorded:(string|number|undefined)[][]=[],said:string[]=[],environment=Object.fromEntries(Object.entries(row.environment).map(([name,value])=>[name,(value as string).replace("{ledger}",hostCapacityDirectoryV1({},process.platform,guard.home))]));
 const run=machineRemovalRunV1("/u/person/.store","cas","age",{checkout:row.workspace,environment,temporary:guard.temporary,home:guard.home,write:line=>{said.push(line);},record:(_checkout,rows)=>{recorded.push(...rows.map(item=>[item.path,item.bytes??undefined,item.count]));}});
 let removed=0;
 for(let index=0;index<1000;index++)if(run.admit()){removed++;run.removed(2);}
 run.close();run.close();
 expect([removed,said.length,recorded]).toEqual(row.reason===null?[1000,0,[["/u/person/.store",2000,1000]]]:[0,1,[]]);
});

test("a copy removes what lies inside itself, an automatic remover in it skips the rest and never throws",()=>{
 const said:string[]=[],facts={checkout:"/u/person/semio/.cache/scratch/c",environment:{HOME:"/u/person"},temporary:guard.temporary,write:(line:string)=>{said.push(line);}};
 expect([copySkipsRemovalV1("sweep","/u/person/semio/.cache/scratch/c/.cache/x",facts),copySkipsRemovalV1("sweep","/u/person/.l/x",facts),copySkipsRemovalV1("spawn",undefined,facts),said.length]).toEqual([false,true,true,2]);
});
