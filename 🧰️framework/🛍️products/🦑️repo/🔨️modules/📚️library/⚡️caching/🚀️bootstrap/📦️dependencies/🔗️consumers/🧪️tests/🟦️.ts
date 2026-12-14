import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {existsSync,lstatSync,mkdirSync,mkdtempSync,readFileSync,readdirSync,rmSync,symlinkSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import Ajv from "ajv";
import schema from "../🧬️schema/🔣️.json";
import fixture from "./🔣️.json";
import {dependencyBindingRootsV1,dependencyBindingsNeutralV1,dependencyConsumerIdV1,dependencyConsumerNeutralRootV1,dependencyConsumerProtocolV1 as protocol,dependencyConsumerSweepV1 as sweep,neutralizeDependencyBindingsV1,observeDependencyConsumerV1,planDependencyConsumerPinsV1,pruneDeadDependencyConsumersV1,readDependencyConsumerPinsV1,readDependencyConsumersV1,registerDependencyConsumerV1,resolveDependencyBindingsV1,findDanglingDependencyLinksV1,dependencyGenerationProvidersV1,repairDanglingDependencyLinksV1,unbindDependencyLinksV1,type DependencyConsumerObservationV1} from "../🟦️.ts";

const ajv=new Ajv({strict:false}).addSchema(schema),validate=(name:string,value:unknown)=>ajv.getSchema(schema.$id+"#/$defs/"+name)!(value),K=(c:string)=>c.repeat(20),G=(c:string)=>c.repeat(64);

test("pins, consumer names and neutral bindings equal the python oracle on every fixture row and satisfy the schema",()=>{
 const oracle=spawnSync("python3",["-I",join(import.meta.dirname,"🐍️.py")],{input:JSON.stringify({cases:fixture.cases,directory:protocol.directory,neutralRoot:protocol.neutralRoot}),encoding:"utf8"});expect(oracle.status,oracle.stderr).toBe(0);
 const expected=JSON.parse(oracle.stdout) as {pins:unknown[];ids:string[];rebase:unknown[]};
 fixture.cases.pins.forEach((row,index)=>{for(const observation of row.observations)expect(validate("Observation",observation),row.name).toBe(true);const pins=planDependencyConsumerPinsV1(row.observations as DependencyConsumerObservationV1[]);expect(pins,row.name).toEqual((expected.pins[index]) as never);expect(validate("Pins",pins),row.name).toBe(true);});
 expect(fixture.cases.ids.map(dependencyConsumerIdV1)).toEqual(expected.ids);
 if(process.platform!=="win32")fixture.cases.rebase.forEach((row,index)=>{expect(neutralizeDependencyBindingsV1(row.bindings,row.workspace,row.storeRoot)).toEqual((expected.rebase[index]) as never);expect(resolveDependencyBindingsV1(neutralizeDependencyBindingsV1(row.bindings,row.workspace,row.storeRoot),row.workspace,row.storeRoot)).toEqual(row.bindings);expect(dependencyBindingRootsV1(row.scope,row.bindings[0]!)).toEqual({workspace:row.workspace,storeRoot:row.storeRoot});});
});

test("two checkouts of one store describe one generation by the identical neutral binding set, and a receipt of an older shape is told apart",()=>{
 if(process.platform==="win32")return;
 const [first,second]=fixture.cases.rebase;
 expect(neutralizeDependencyBindingsV1(first!.bindings,first!.workspace,first!.storeRoot)).toEqual(neutralizeDependencyBindingsV1(second!.bindings,second!.workspace,second!.storeRoot));
 expect(dependencyBindingsNeutralV1(neutralizeDependencyBindingsV1(first!.bindings,first!.workspace,first!.storeRoot),first!.storeRoot)).toBe(true);
 expect(dependencyBindingsNeutralV1(first!.bindings,first!.storeRoot)).toBe(false);expect(dependencyBindingsNeutralV1([],first!.storeRoot)).toBe(false);
 expect(()=>neutralizeDependencyBindingsV1([{sourceDirectory:"/elsewhere/node_modules",targetDirectory:"/store/m/j/x/node_modules"}],first!.workspace,first!.storeRoot)).toThrow();
 expect(dependencyConsumerNeutralRootV1("/store/m")).toBe(join("/store/m",protocol.directory,protocol.neutralRoot));
});

const store=()=>{const root=mkdtempSync(join(tmpdir(),"dgk-"));mkdirSync(join(root,"j",K("a"),"node_modules"),{recursive:true});mkdirSync(join(root,"j",K("b"),"node_modules"),{recursive:true});return root;};

test("a registration is a closed record, replaces the row of its scope only, and writes nothing when nothing changed",()=>{
 const root=store(),workspace=mkdtempSync(join(tmpdir(),"dgw-"));
 try{
  expect(readDependencyConsumersV1(root).status).toBe("absent");
  const first=registerDependencyConsumerV1(root,workspace,[{scope:".",generation:G("a"),links:["node_modules","x/node_modules"]}],1000);
  expect(first).toEqual({id:dependencyConsumerIdV1(workspace),changed:true,dropped:[]});
  const file=join(root,protocol.directory,first.id+protocol.suffix),text=readFileSync(file,"utf8");expect(validate("Consumer",JSON.parse(text))).toBe(true);
  expect(registerDependencyConsumerV1(root,workspace,[{scope:".",generation:G("a"),links:["x/node_modules","node_modules"]}],2000).changed).toBe(false);expect(readFileSync(file,"utf8")).toBe(text);
  expect(registerDependencyConsumerV1(root,workspace,[{scope:"hub",generation:G("b"),links:["hub/node_modules"]}],3000).changed).toBe(true);
  const rows=readDependencyConsumersV1(root).consumers[0]!.value;expect(rows.rows.map(row=>[row.scope,row.generation])).toEqual([[".",G("a")],["hub",G("b")]]);expect(rows.atMs).toBe(3000);
  expect(registerDependencyConsumerV1(root,workspace,[{scope:".",generation:G("b"),links:["node_modules"]}],4000).changed).toBe(true);
  expect(readDependencyConsumersV1(root).consumers[0]!.value.rows.map(row=>[row.scope,row.generation])).toEqual([[".",G("b")],["hub",G("b")]]);
  expect(readdirSync(join(root,protocol.directory))).toEqual([first.id+protocol.suffix]);
 }finally{rmSync(root,{recursive:true,force:true});rmSync(workspace,{recursive:true,force:true});}
});

test("what a consumer pins is read from its own links: a link resolving into another generation pins that one, a missing root is dead, an unreadable record pins nothing known",()=>{
 const root=store(),live=mkdtempSync(join(tmpdir(),"dgw-")),gone=mkdtempSync(join(tmpdir(),"dgw-"));
 try{
  symlinkSync(join(root,"j",K("b"),"node_modules"),join(live,"node_modules"));
  registerDependencyConsumerV1(root,live,[{scope:".",generation:G("a"),links:["node_modules","missing/node_modules"]}]);
  registerDependencyConsumerV1(root,gone,[{scope:".",generation:G("a"),links:["node_modules"]}]);
  const record=readDependencyConsumersV1(root).consumers.find(row=>row.value.root===live)!;
  expect(observeDependencyConsumerV1(root,record.id,record.value).rows[0]!.targets).toEqual([null,K("b")]);
  rmSync(gone,{recursive:true,force:true});
  const pins=readDependencyConsumerPinsV1(root)!;expect(pins.bound).toEqual([K("a"),K("b")]);expect(pins.dead).toEqual([dependencyConsumerIdV1(gone)]);
  expect(pruneDeadDependencyConsumersV1(root,pins.dead)).toEqual(pins.dead);expect(readDependencyConsumersV1(root).consumers.map(row=>row.value.root)).toEqual([live]);
  writeFileSync(join(root,protocol.directory,dependencyConsumerIdV1(live)+protocol.suffix),"{broken");
  expect(readDependencyConsumersV1(root).status).toBe("unreadable");expect(readDependencyConsumerPinsV1(root)).toBeUndefined();
 }finally{rmSync(root,{recursive:true,force:true});rmSync(live,{recursive:true,force:true});rmSync(gone,{recursive:true,force:true});}
});

test("a record that does not belong to the name of its file, or exceeds its bounds, makes the registry unreadable instead of being trusted",()=>{
 const root=store(),workspace=mkdtempSync(join(tmpdir(),"dgw-"));
 try{
  registerDependencyConsumerV1(root,workspace,[{scope:".",generation:G("a"),links:[]}]);
  const file=join(root,protocol.directory,dependencyConsumerIdV1(workspace)+protocol.suffix),value=JSON.parse(readFileSync(file,"utf8"));
  writeFileSync(file,JSON.stringify({...value,root:workspace+"x"}));expect(readDependencyConsumersV1(root).status).toBe("unreadable");
  writeFileSync(file,JSON.stringify({...value,rows:[{scope:".",generation:"short",links:[]}]}));expect(readDependencyConsumersV1(root).status).toBe("unreadable");
  expect(()=>dependencyConsumerIdV1("relative/root")).toThrow();
 }finally{rmSync(root,{recursive:true,force:true});rmSync(workspace,{recursive:true,force:true});}
});

test("a replaced row names the links no row binds any more, and unbinding removes only store links, so no dropped link outlives the pin of its generation",()=>{
 if(process.platform==="win32")return;
 const root=store(),workspace=mkdtempSync(join(tmpdir(),"dgw-")),foreign=mkdtempSync(join(tmpdir(),"dgf-"));
 try{
  mkdirSync(join(workspace,"a"),{recursive:true});mkdirSync(join(workspace,"b"),{recursive:true});mkdirSync(join(workspace,"c"),{recursive:true});
  symlinkSync(join(root,"j",K("a"),"node_modules"),join(workspace,"a","node_modules"));symlinkSync(join(root,"j",K("a"),"node_modules"),join(workspace,"b","node_modules"));symlinkSync(foreign,join(workspace,"c","node_modules"));
  registerDependencyConsumerV1(root,workspace,[{scope:".",generation:G("a"),links:["a/node_modules","b/node_modules","c/node_modules"]}]);
  const next=registerDependencyConsumerV1(root,workspace,[{scope:".",generation:G("b"),links:["b/node_modules"]}]);
  expect(next.dropped).toEqual(["a/node_modules","c/node_modules"]);
  expect(unbindDependencyLinksV1(root,workspace,next.dropped)).toEqual(["a/node_modules"]);
  expect(existsSync(join(workspace,"a","node_modules"))).toBe(false);expect(lstatSync(join(workspace,"c","node_modules")).isSymbolicLink()).toBe(true);expect(lstatSync(join(workspace,"b","node_modules")).isSymbolicLink()).toBe(true);
 }finally{rmSync(root,{recursive:true,force:true});rmSync(workspace,{recursive:true,force:true});rmSync(foreign,{recursive:true,force:true});}
});

test("a dangling store link is found, unbound and swept once per interval without a person, while live links, foreign links and node_modules contents stay",()=>{
 if(process.platform==="win32")return;
 const root=store(),workspace=mkdtempSync(join(tmpdir(),"dgw-")),T=1e12;
 try{
  for(const directory of ["live","retired","foreign","deep/inside/node_modules/pkg","target/x"])mkdirSync(join(workspace,directory),{recursive:true});
  const retired=join(root,"j",K("c"),"w","7","node_modules");
  symlinkSync(join(root,"j",K("a"),"node_modules"),join(workspace,"live","node_modules"));symlinkSync(retired,join(workspace,"retired","node_modules"));symlinkSync(join(workspace,"nowhere"),join(workspace,"foreign","node_modules"));
  symlinkSync(retired,join(workspace,"deep/inside/node_modules/pkg/node_modules"));symlinkSync(retired,join(workspace,"target/x/node_modules"));symlinkSync(retired,join(workspace,"retired",".66bae2bd1d8"));symlinkSync(join(workspace,"nowhere"),join(workspace,"retired","other-link"));symlinkSync(join(root,"j",K("a"),"node_modules"),join(workspace,"live",".aaaa11112222"));
  expect(findDanglingDependencyLinksV1(root,workspace)).toEqual(["retired/.66bae2bd1d8","retired/node_modules"]);
  expect(repairDanglingDependencyLinksV1(root,workspace,()=>{},T)).toEqual(["retired/.66bae2bd1d8","retired/node_modules"]);expect(lstatSync(join(workspace,"retired","other-link")).isSymbolicLink()).toBe(true);expect(lstatSync(join(workspace,"live",".aaaa11112222")).isSymbolicLink()).toBe(true);
  expect(existsSync(join(root,protocol.directory,dependencyConsumerIdV1(workspace)+sweep.suffix))).toBe(true);
  expect(findDanglingDependencyLinksV1(root,workspace)).toEqual([]);expect(lstatSync(join(workspace,"live","node_modules")).isSymbolicLink()).toBe(true);expect(lstatSync(join(workspace,"foreign","node_modules")).isSymbolicLink()).toBe(true);
  symlinkSync(retired,join(workspace,"retired","node_modules"));
  expect(repairDanglingDependencyLinksV1(root,workspace,()=>{},T+1)).toEqual([]);expect(lstatSync(join(workspace,"retired","node_modules")).isSymbolicLink()).toBe(true);
  expect(repairDanglingDependencyLinksV1(root,workspace,()=>{},T+sweep.intervalMs)).toEqual(["retired/node_modules"]);
  symlinkSync(retired,join(workspace,"retired","node_modules"));writeFileSync(join(root,protocol.directory,dependencyConsumerIdV1(workspace)+sweep.suffix),JSON.stringify({version:1,rules:sweep.rules-1,atMs:T+sweep.intervalMs+1}));
  expect(repairDanglingDependencyLinksV1(root,workspace,()=>{},T+sweep.intervalMs+2)).toEqual(["retired/node_modules"]);
  symlinkSync(retired,join(workspace,"retired","node_modules"));registerDependencyConsumerV1(root,workspace,[{scope:".",generation:G("c"),links:["retired/node_modules"]}]);
  expect(repairDanglingDependencyLinksV1(root,workspace,()=>{},T+sweep.intervalMs+1)).toEqual(["retired/node_modules"]);
 }finally{rmSync(root,{recursive:true,force:true});rmSync(workspace,{recursive:true,force:true});}
});

test("a provider generation that a pinned generation aliases into stays pinned, transitively, so the collector never retires it",()=>{
 if(process.platform==="win32")return;
 const root=store(),workspace=mkdtempSync(join(tmpdir(),"dgw-"));
 try{
  mkdirSync(join(root,"j",K("c"),"node_modules","react"),{recursive:true});mkdirSync(join(root,"j",K("d"),"node_modules","@s"),{recursive:true});mkdirSync(join(root,"j",K("e"),"node_modules"),{recursive:true});
  symlinkSync(join(root,"j",K("c"),"node_modules","react"),join(root,"j",K("b"),"node_modules","react"));
  symlinkSync(join(root,"j",K("d"),"node_modules","@s"),join(root,"j",K("c"),"node_modules","@alias"));
  mkdirSync(join(root,"j",K("c"),"node_modules","@alias2"),{recursive:true});symlinkSync(join(root,"j",K("d"),"node_modules","@s"),join(root,"j",K("c"),"node_modules","@alias2","s"));
  symlinkSync(join(root,"j",K("b"),"node_modules"),join(workspace,"node_modules"));
  registerDependencyConsumerV1(root,workspace,[{scope:".",generation:G("b"),links:["node_modules"]}]);
  expect(dependencyGenerationProvidersV1(root,K("b"))).toEqual([K("c")]);
  const pins=readDependencyConsumerPinsV1(root)!;
  expect(pins.bound).toEqual([K("b"),K("c"),K("d")]);expect(pins.bound).not.toContain(K("a"));expect(pins.bound).not.toContain(K("e"));
 }finally{rmSync(root,{recursive:true,force:true});rmSync(workspace,{recursive:true,force:true});}
});
