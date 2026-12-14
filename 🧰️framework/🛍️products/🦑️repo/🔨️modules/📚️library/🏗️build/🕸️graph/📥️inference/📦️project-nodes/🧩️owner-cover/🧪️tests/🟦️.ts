/** 🧩️ Contract: a record inferred for a wider selection of an owner answers a narrower selection at the same tree and inputs, projected to the asked targets, and never answers when the inputs, the declaration or the tree key differ, when the wide record is a failure, or when the selection selects everything. The covering stems equal an independent CPython model.
 * @see ../🟨️.mjs */
import{afterAll,expect,test}from"bun:test";
import{createHash}from"node:crypto";
import{existsSync,mkdtempSync,readFileSync,realpathSync,rmSync,writeFileSync}from"node:fs";
import{tmpdir}from"node:os";
import{join}from"node:path";
import{spawnSync}from"node:child_process";
import{coverOwnerRecordV1,coveringOwnerSelectionsV1,ownerSelectionPathV1,projectOwnerValueV1,recordOwnerSelectionV1}from"../🟨️.mjs";
import{ownerRecordKeyV1}from"../../📋️present/🟨️.mjs";

const roots:string[]=[],oracle=join(import.meta.dir,"🐍️.py");
afterAll(()=>{for(const root of roots)rmSync(root,{recursive:true,force:true});});
const directory=()=>{const root=realpathSync(mkdtempSync(join(realpathSync(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir()),"cover-")));roots.push(root);return root;};
const sha=(text:string)=>createHash("sha256").update(text).digest("hex");
const root="🧰️framework/📦️owner";
type Selection={selectedTargets:string[]|null;selectedInputs:string[]};
const keyWith=(head:string,json:unknown)=>(selection:{selectedTargets:readonly string[];selectedInputs:readonly string[]})=>[head,root,json,selection.selectedTargets,selection.selectedInputs];
const ports=(imports:string[]=[])=>({digestOf:(key:unknown)=>sha(JSON.stringify(key)),exportRecord:(path:string)=>existsSync(path)?JSON.parse(readFileSync(path,"utf8")):undefined,importRecord:async(path:string,portable:unknown)=>{imports.push(path);writeFileSync(path,JSON.stringify(portable));return true;}});
const value=(...names:string[])=>({name:"owner",targets:Object.fromEntries(names.map(name=>[name,{command:name}]))});
const publish=(dir:string,selection:Selection,head:string,json:unknown,project:unknown)=>{
 const path=join(dir,ownerRecordKeyV1(root,selection)+".json");
 writeFileSync(path,JSON.stringify({digest:ports().digestOf(keyWith(head,json)({selectedTargets:selection.selectedTargets!,selectedInputs:selection.selectedInputs})),authority:[],observations:[{kind:"file",path:"/w/a",fact:{v:1}}],image:JSON.stringify(project)}));
 recordOwnerSelectionV1(path,selection);return path;
};
const ask=(dir:string,selection:Selection,head="H",json:unknown={d:1},imports:string[]=[])=>coverOwnerRecordV1({directory:dir,root,selection,cachePath:join(dir,ownerRecordKeyV1(root,selection)+".json"),keyOf:keyWith(head,json),ports:ports(imports)});

test("a wide record answers a narrow selection at the same head, declaration and inputs, projected to the asked targets",async()=>{
 const dir=directory(),imports:string[]=[];
 publish(dir,{selectedTargets:["test","build","lint"],selectedInputs:["x"]},"H",{d:1},value("build","test","lint"));
 const narrow:Selection={selectedTargets:["build"],selectedInputs:["x"]};
 const used=await ask(dir,narrow,"H",{d:1},imports);
 expect(used?.selectedTargets).toEqual(["test","build","lint"]);
 const path=join(dir,ownerRecordKeyV1(root,narrow)+".json"),stored=JSON.parse(readFileSync(path,"utf8"));
 expect(imports).toEqual([path]);
 expect(stored.digest).toBe(ports().digestOf(keyWith("H",{d:1})({selectedTargets:["build"],selectedInputs:["x"]})));
 expect(JSON.parse(stored.image)).toEqual(value("build"));expect(stored.observations).toEqual([{kind:"file",path:"/w/a",fact:{v:1}}]);
 expect(existsSync(ownerSelectionPathV1(path))).toBe(true);
 expect((await ask(dir,narrow,"H",{d:1},imports))).toBeUndefined();expect(imports.length).toBe(1);
});

test("a narrower record chains: the derived record answers a still narrower selection",async()=>{
 const dir=directory();
 publish(dir,{selectedTargets:["a","b","c"],selectedInputs:[]},"H",{d:1},value("a","b","c"));
 expect(await ask(dir,{selectedTargets:["a","b"],selectedInputs:[]})).toBeDefined();
 const third=await ask(dir,{selectedTargets:["a"],selectedInputs:[]});
 expect(third?.selectedTargets).toEqual(["a","b"]);
});

test("a record whose inputs, declaration or tree key differ never answers",async()=>{
 const dir=directory(),imports:string[]=[];
 publish(dir,{selectedTargets:["a","b"],selectedInputs:["x"]},"H",{d:1},value("a","b"));
 expect(await ask(dir,{selectedTargets:["a"],selectedInputs:[]},"H",{d:1},imports)).toBeUndefined();
 expect(await ask(dir,{selectedTargets:["a"],selectedInputs:["y"]},"H",{d:1},imports)).toBeUndefined();
 expect(await ask(dir,{selectedTargets:["a"],selectedInputs:["x"]},"OTHER",{d:1},imports)).toBeUndefined();
 expect(await ask(dir,{selectedTargets:["a"],selectedInputs:["x"]},"H",{d:2},imports)).toBeUndefined();
 expect(imports).toEqual([]);
 expect(await ask(dir,{selectedTargets:["a"],selectedInputs:["x"]},"H",{d:1},imports)).toBeDefined();
});

test("a failed wide record, a record without the asked target, an equal selection and a whole selection never answer",async()=>{
 const dir=directory();
 publish(dir,{selectedTargets:["a","b"],selectedInputs:[]},"H",{d:1},{unavailable:{reason:"x"},targets:{a:{},b:{}}});
 expect(await ask(dir,{selectedTargets:["a"],selectedInputs:[]})).toBeUndefined();
 const other=directory();
 publish(other,{selectedTargets:["a","b"],selectedInputs:[]},"H",{d:1},value("a"));
 expect(await ask(other,{selectedTargets:["b"],selectedInputs:[]})).toBeUndefined();
 expect(await ask(other,{selectedTargets:["a","b"],selectedInputs:[]})).toBeUndefined();
 expect(await ask(other,{selectedTargets:null,selectedInputs:[]})).toBeUndefined();
 expect(projectOwnerValueV1(null,["a"])).toBeUndefined();
});

test("the covering stems equal the independent Python model on 80 seeded directories",()=>{
 let seed=7;const random=(n:number)=>{seed=(seed*1103515245+12345)%2147483648;return seed%n;};
 const pool=["build","test","lint"],cases:unknown[]=[],actual:unknown[]=[];
 for(let index=0;index<80;index++){
  const dir=directory(),owner="🧰️framework/o"+random(3),names:string[]=[],selections:Record<string,unknown>={};
  const draw=()=>{const picked=pool.filter(()=>random(2)===0);return picked.length?picked:[pool[random(3)]!];};
  const inputsOf=()=>[["x"],[]][random(2)]!;
  for(let at=0;at<3+random(5);at++){
   const targets=draw(),inputs=inputsOf(),record=ownerRecordKeyV1(owner,{selectedTargets:targets,selectedInputs:inputs}),mode=random(5);
   if(mode<4){names.push(record+".json");writeFileSync(join(dir,record+".json"),"{}");}
   if(mode!==3&&mode!==4||mode===4){names.push(record+".selection.json");writeFileSync(join(dir,record+".selection.json"),JSON.stringify({version:1,selectedTargets:targets,selectedInputs:inputs}));selections[record+".selection.json"]={selectedTargets:targets,selectedInputs:inputs};}
  }
  const targets=draw(),inputs=inputsOf();
  cases.push({root:owner,targets,inputs,names,selections});
  actual.push(coveringOwnerSelectionsV1(dir,owner,{selectedTargets:targets,selectedInputs:inputs}).map(found=>found.key));
 }
 const file=join(directory(),"cases.json");writeFileSync(file,JSON.stringify({cases}));
 const run=spawnSync("python3",["-I",oracle,file],{encoding:"utf8",maxBuffer:1<<26});expect(run.status,run.stderr).toBe(0);expect(actual).toEqual(JSON.parse(run.stdout));
 expect(actual.some(each=>(each as string[]).length>0)).toBe(true);
});
