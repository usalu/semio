/** 🧭️ Contract: the inventory of the closure of a target lists only the directories of the projects of that closure and the declared paths, is equal to the full scan restricted to the same areas (also for a registry that moved, which is answered by the full scan itself), reuses a project the change feed or its own stamps prove unchanged without listing it, scans the whole tree only when the project set moved, stops when cancelled and reports progress. The members equal an independent model written in Python (`os.walk`) and a crawl by the third-party `fdir`.
 * @see ../🟦️.ts */
import{expect,test}from"bun:test";
import Ajv2020 from"ajv/dist/2020";
import{fdir}from"fdir";
import{mkdirSync,mkdtempSync,rmSync,statSync,utimesSync,writeFileSync}from"node:fs";
import{tmpdir}from"node:os";
import{dirname,join}from"node:path";
import{fileURLToPath}from"node:url";
import{testPythonV1}from"../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import{ROSTER_RULES_V1}from"../../🧭️roster/🟨️.mjs";
import{walkFrontierV1}from"../../🕰️generations/🌿️frontier-walk/🟨️.mjs";
import{diffFrontiersV1}from"../../🕰️generations/🧭️frontier/🟨️.mjs";
import{inventoryWholeV1,readSliceInventoryV1,sliceChangesOfFrontierV1,sliceClosureV1,sliceProjectSetV1,sliceReachableV1,type SliceCursorV1,type SliceFeedV1,type SliceInventoryV1,type SliceOwnerV1,type SlicePortsV1,type SliceProgressV1}from"../🟦️.ts";
import{nodeSlicePortsV1}from"../🔌️node/🟦️.ts";
import schema from"../🧬️schema/🔣️.json";
import fixture from"./🧫️fixtures/🔣️.json";

type Rule={excluded:string[];basenames:string[];suffixes:string[]};
type Step={name:string;edit:Record<string,string|null>;owners?:SliceOwnerV1[];expect:{mode:"closure"|"full";reason?:string;walked:string[];stamped:string[];reused:string[];listed?:number;members:string[]}};
type Scenario={id:string;feed:boolean;files:Record<string,string>;owners:SliceOwnerV1[];closure:string[];declared:string[];steps:Step[]};
const document=fixture as unknown as {walk:Rule;scenarios:Scenario[]};
type Event={kind:"a"|"m"|"r";directory:0|1;path:string};

const here=dirname(fileURLToPath(import.meta.url)),rule:Rule=document.walk,python=testPythonV1();
const member=(file:string)=>{const name=file.slice(file.lastIndexOf("/")+1);return rule.basenames.includes(name)||rule.suffixes.some(suffix=>name.endsWith(suffix));};
const descends=(name:string)=>!rule.excluded.includes(name);
const under=(root:string,path:string)=>root===""||path===root||path.startsWith(root+"/");
const aged=(step:number)=>new Date(Date.UTC(2020,0,1)+step*3_600_000);

function ageDirectory(root:string,directory:string,step:number){utimesSync(directory===""?root:join(root,directory),aged(step),aged(step));}

function materialize(root:string,files:Record<string,string|null>,step:number,events?:Event[]){
  for(const [path,content] of Object.entries(files)){
    const target=join(root,path),parts=path.split("/"),created:string[]=[];
    for(let at=1;at<parts.length;at++){const directory=parts.slice(0,at).join("/");try{statSync(join(root,directory));}catch{created.push(directory);}}
    let existed=true;try{statSync(target);}catch{existed=false;}
    if(content===null){rmSync(target,{force:true});events?.push({kind:"r",directory:0,path});}
    else{mkdirSync(dirname(target),{recursive:true});writeFileSync(target,content);events?.push({kind:existed?"m":"a",directory:0,path});}
    for(const directory of created)events?.push({kind:"a",directory:1,path:directory});
    ageDirectory(root,parts.length>1?parts.slice(0,-1).join("/"):"",step);
    for(const directory of created)ageDirectory(root,directory,step);
  }
}

function portsOf(root:string,listed:string[],extra:Partial<SlicePortsV1>={}):SlicePortsV1{return nodeSlicePortsV1(root,{descends,member,...extra},directory=>listed.push(directory));}

function feedOf(events:Event[]):SliceFeedV1{
  return{
    async cursor():Promise<SliceCursorV1>{return{epoch:"test",seq:events.length};},
    async since(from,roots){return{exact:true as const,cursor:{epoch:"test",seq:events.length},rows:events.slice(from.seq).filter(event=>roots.some(root=>under(root,event.path))).map(event=>[event.kind,event.directory,event.path] as const)};},
  };
}

function restrict(members:readonly string[],owners:readonly SliceOwnerV1[],closure:readonly string[],declared:readonly string[]){
  const roots=new Map(owners.map(owner=>[owner.name,owner.root==="."?"":owner.root])),kept=new Set<string>();
  for(const name of closure){const root=roots.get(name)!;for(const path of members)if(root===""?!path.includes("/"):under(root,path))kept.add(path);}
  for(const path of declared)if(!closure.some(name=>roots.get(name)!==""&&under(roots.get(name)!,path)))for(const found of members)if(under(path,found))kept.add(found);
  return[...kept].sort();
}

async function crawl(root:string){return(await new fdir().withRelativePaths().exclude(name=>!descends(name)).filter(path=>member(path)).crawl(root).withPromise()).map(path=>path.split("\\").join("/")).sort();}

const cases=document.scenarios;

test("the fixture of the scenarios obeys its schema",()=>{
  const validate=new Ajv2020({strict:true,allErrors:true}).compile(schema);
  expect(validate(fixture),JSON.stringify(validate.errors)).toBe(true);
});

test("the independent Python model (os.walk) holds the stored members of every step",async()=>{
  const run=Bun.spawnSync([python!,"-I",join(here,"🐍️.py"),"--check"]);
  expect(run.stderr.toString()).toBe("");
  expect(run.exitCode).toBe(0);
  expect(JSON.parse(run.stdout.toString()).mismatches).toEqual([]);
});

for(const scenario of cases)test("scenario "+scenario.id,async()=>{
  const root=mkdtempSync(join(tmpdir(),"slice-inventory-"));
  try{
    const events:Event[]=[];let owners:SliceOwnerV1[]=scenario.owners,previous:SliceInventoryV1|undefined,files:Record<string,string|null>={...scenario.files};
    materialize(root,files,0);
    const directories:string[]=[];for(const path of Object.keys(files))for(let at=1;at<path.split("/").length;at++)directories.push(path.split("/").slice(0,at).join("/"));
    for(const directory of new Set(directories))ageDirectory(root,directory,0);
    ageDirectory(root,"",0);
    for(const [at,step] of scenario.steps.entries()){
      if(at>0)materialize(root,step.edit,at,events);
      owners=step.owners??owners;files={...files,...step.edit};
      const request={owners,closure:scenario.closure,declared:scenario.declared,...previous?{previous}:{}},listed:string[]=[];
      const read=await readSliceInventoryV1(portsOf(root,listed,scenario.feed?{feed:feedOf(events)}:{}),request);
      const label=scenario.id+" / "+step.name;
      expect(read.mode,label).toBe(step.expect.mode);
      expect(read.reason,label).toBe(step.expect.reason);
      expect([...read.walked].sort(),label).toEqual([...step.expect.walked].sort());
      expect([...read.stamped].sort(),label).toEqual([...step.expect.stamped].sort());
      expect([...read.reused].sort(),label).toEqual([...step.expect.reused].sort());
      const paths=read.inventory.members.map(row=>row[0]);
      expect(paths,label).toEqual(step.expect.members);
      expect(paths,label).toEqual(restrict(await crawl(root),owners,scenario.closure,scenario.declared));
      const full=await inventoryWholeV1(portsOf(root,[]),request);
      expect(read.inventory.members,label).toEqual(full.closure.members);
      expect(read.inventory.digest,label).toBe(full.closure.digest);
      if(step.expect.listed!==undefined)expect(read.listed,label).toBe(step.expect.listed);
      if(read.mode==="closure"){
        const areas=read.walked.map(name=>read.inventory.areas[name]!),allowed=(directory:string)=>areas.some(area=>area.recursive?under(area.root,directory):directory===area.root);
        expect(listed.filter(directory=>!allowed(directory)),label+": a directory outside the walked areas was listed").toEqual([]);
        if(read.walked.length===0)expect(read.listed,label).toBe(0);
        expect(listed.filter(directory=>directory.startsWith("pkg/other")||directory.startsWith("docs")),label).toEqual([]);
      }
      previous=read.inventory;
    }
  }finally{rmSync(root,{recursive:true,force:true});}
});

test("a closure read lists strictly fewer directories than a full scan, and none below an unrelated project",async()=>{
  const root=mkdtempSync(join(tmpdir(),"slice-inventory-"));
  try{
    const scenario=cases[0]!;materialize(root,{...scenario.files},0);
    const request={owners:scenario.owners,closure:["app"],declared:[] as string[]},narrow:string[]=[],wide:string[]=[];
    await readSliceInventoryV1(portsOf(root,narrow),request);await inventoryWholeV1(portsOf(root,wide),request);
    expect(narrow.length).toBeLessThan(wide.length);
    expect(narrow.every(directory=>under("pkg/app",directory))).toBe(true);
    expect(narrow).not.toContain("");
  }finally{rmSync(root,{recursive:true,force:true});}
});

test("the walk rule of the repository gives the same inventory as the crawl of fdir",async()=>{
  const root=mkdtempSync(join(tmpdir(),"slice-inventory-"));
  try{
    const files:Record<string,string>={"📋️project.json":"{}","a/📋️project.json":"{}","a/src/x.ts":"1","a/node_modules/m/📋️project.json":"{}","a/🗑️generated/g.ts":"1","a/.cache/c.json":"1","b/📋️project.json":"{}","b/dist/d.json":"1","b/src/y.ts":"1"};
    materialize(root,files,0);
    const real=portsOf(root,[],{descends:ROSTER_RULES_V1.descends,member:file=>file.endsWith(".json")||file.endsWith(".ts")}),owners:SliceOwnerV1[]=[{name:"a",root:"a",manifest:"a/📋️project.json"},{name:"b",root:"b",manifest:"b/📋️project.json"}];
    const read=await readSliceInventoryV1(real,{owners,closure:["a","b"]}),found=(await new fdir().withRelativePaths().exclude((name,path)=>!ROSTER_RULES_V1.descends(name,path.replace(root+"/","").replace(/\/$/u,""),path.replace(root+"/","").replace(/\/$/u,"").split("/").slice(0,-1).join("/"))).filter(path=>path.endsWith(".json")||path.endsWith(".ts")).crawl(root).withPromise()).sort();
    expect(read.inventory.members.map(row=>row[0])).toEqual(found.filter(path=>path.startsWith("a/")||path.startsWith("b/")));
    expect(read.inventory.members.map(row=>row[0])).not.toContain("a/node_modules/m/📋️project.json");
  }finally{rmSync(root,{recursive:true,force:true});}
});

test("a refused feed falls back to the stamps and the answer stays equal",async()=>{
  const root=mkdtempSync(join(tmpdir(),"slice-inventory-"));
  try{
    const scenario=cases[1]!;materialize(root,{...scenario.files},0);
    for(const directory of ["pkg","pkg/app","pkg/app/src","pkg/lib","pkg/lib/src","pkg/other","pkg/other/src",""])ageDirectory(root,directory,0);
    const refused:SliceFeedV1={async cursor(){return{exact:false as const};},async since(){return{exact:false as const};}},request={owners:scenario.owners,closure:scenario.closure,declared:scenario.declared};
    const first=await readSliceInventoryV1(portsOf(root,[],{feed:refused}),request),second=await readSliceInventoryV1(portsOf(root,[],{feed:refused}),{...request,previous:first.inventory});
    expect(second.walked).toEqual([]);expect(second.listed).toBe(0);expect(second.stamped.length).toBe(Object.keys(first.inventory.areas).length);
    expect(second.inventory.members).toEqual(first.inventory.members);
  }finally{rmSync(root,{recursive:true,force:true});}
});

test("a read stops when cancelled and reports progress that only moves forward",async()=>{
  const root=mkdtempSync(join(tmpdir(),"slice-inventory-"));
  try{
    const scenario=cases[0]!;materialize(root,{...scenario.files},0);
    const request={owners:scenario.owners,closure:scenario.closure,declared:scenario.declared},events:SliceProgressV1[]=[];
    await readSliceInventoryV1(portsOf(root,[],{progress:event=>events.push(event)}),request);
    const walks=events.filter(event=>event.phase==="walk");
    expect(walks.length).toBeGreaterThan(0);
    expect(walks.every((event,at)=>event.done<=event.total&&(at===0||event.done>=walks[at-1]!.done))).toBe(true);
    const before=new AbortController();before.abort(new Error("cancelled"));
    await expect(readSliceInventoryV1(portsOf(root,[],{signal:before.signal}),request)).rejects.toThrow("cancelled");
    const during=new AbortController();let lists=0;
    const slow=portsOf(root,[],{signal:during.signal});
    await expect(readSliceInventoryV1({...slow,list:async directory=>{if(++lists===2)during.abort(new Error("cancelled midway"));return slow.list(directory);}},request)).rejects.toThrow("cancelled midway");
    expect(lists).toBeLessThan(10);
  }finally{rmSync(root,{recursive:true,force:true});}
});

test("the closure is discovered level by level from the sealed edges, cancellable, and an unknown project fails",async()=>{
  const owners:SliceOwnerV1[]=["a","b","c","d","z"].map(name=>({name,root:"p/"+name,manifest:"p/"+name+"/📋️project.json"})),edges:Record<string,string[]>={a:["b","c"],b:["c"],c:["d"],d:[],z:["a"]},asked:string[]=[],progress:SliceProgressV1[]=[];
  const closure=await sliceClosureV1({owners,roots:["a"],neighbors:name=>{asked.push(name);return edges[name]!;},progress:event=>progress.push(event)});
  expect(closure).toEqual(["a","b","c","d"]);
  expect(asked.sort()).toEqual(["a","b","c","d"]);
  expect(progress.at(-1)).toEqual({phase:"closure",done:4,total:4});
  await expect(sliceClosureV1({owners,roots:["nope"],neighbors:()=>[]})).rejects.toMatchObject({code:"SLICE_UNKNOWN_PROJECT"});
  const controller=new AbortController();controller.abort(new Error("stop"));
  await expect(sliceClosureV1({owners,roots:["a"],neighbors:()=>[],signal:controller.signal})).rejects.toThrow("stop");
});

test("the project set digest ignores order and moves with every project that appears, vanishes or moves",()=>{
  const rows:SliceOwnerV1[]=[{name:"a",root:"p/a",manifest:"p/a/📋️project.json"},{name:"b",root:"p/b",manifest:"p/b/📋️project.json"}];
  expect(sliceProjectSetV1([...rows].reverse())).toBe(sliceProjectSetV1(rows));
  expect(sliceProjectSetV1(rows.slice(1))).not.toBe(sliceProjectSetV1(rows));
  expect(sliceProjectSetV1([rows[0]!,{...rows[1]!,root:"q/b"}])).not.toBe(sliceProjectSetV1(rows));
});

test("a root is reachable only when the full walk would enter every directory above it",()=>{
  expect(sliceReachableV1({descends},"pkg/app")).toBe(true);
  expect(sliceReachableV1({descends},"pkg/app/node_modules/dep")).toBe(false);
  expect(sliceReachableV1({descends},"")).toBe(true);
});

test("the changes of a closure equal the diff of the whole sealed frontier restricted to the closure, and nothing outside it is listed",async()=>{
  const root=mkdtempSync(join(tmpdir(),"slice-inventory-"));
  try{
    const files:Record<string,string>={"📋️project.json":"{}","top.ts":"1","pkg/app/📋️project.json":"{}","pkg/app/src/a.ts":"1","pkg/lib/📋️project.json":"{}","pkg/lib/src/l.ts":"1","pkg/other/📋️project.json":"{}","pkg/other/src/o.ts":"1","docs/x/y/z.ts":"1"};
    materialize(root,files,0);
    for(const directory of ["","pkg","pkg/app","pkg/app/src","pkg/lib","pkg/lib/src","pkg/other","pkg/other/src","docs","docs/x","docs/x/y"])ageDirectory(root,directory,0);
    const listed:string[]=[],ports=portsOf(root,listed),walkPorts={list:ports.list,stat:async(path:string)=>ports.stat(path==="."?"":path),descend:(name:string,path:string,parent:string)=>descends(name),member};
    const walk=async()=>{const found=await walkFrontierV1({...walkPorts,list:directory=>ports.list(directory==="."?"":directory)});return{capturedAt:Date.now(),directories:found.directories as [string,number,number][],members:found.members as [string,number][]};};
    const sealed=await walk();
    materialize(root,{"pkg/app/src/new.ts":"1","pkg/other/src/o2.ts":"1","docs/x/y/w.ts":"1","top2.ts":"1","pkg/lib/src/l.ts":null},1);
    const now=await walk(),roots=["pkg/app","pkg/lib","."],inside=(path:string)=>path==="."?true:roots.some(area=>area==="."?!path.includes("/"):under(area,path));
    const expected=diffFrontiersV1(sealed,now).filter(change=>inside(change.path)).map(change=>change.kind+":"+change.path);
    listed.length=0;
    const answer=await sliceChangesOfFrontierV1(ports,sealed,roots);
    expect(answer.changes.map(change=>change.kind+":"+change.path)).toEqual(expected);
    expect(expected.length).toBeGreaterThan(0);
    expect(listed.filter(directory=>directory!==""&&!under("pkg/app",directory)&&!under("pkg/lib",directory))).toEqual([]);
    expect(answer.stamped.length+answer.walked.length).toBe(roots.length);
    listed.length=0;
    const quiet=await sliceChangesOfFrontierV1(ports,now,roots);
    expect(quiet.changes).toEqual([]);expect(quiet.walked).toEqual([]);expect(listed).toEqual([]);
  }finally{rmSync(root,{recursive:true,force:true});}
});
