import{afterAll,expect,test}from"bun:test";
import{mkdirSync,mkdtempSync,readdirSync,realpathSync,rmSync,utimesSync,writeFileSync,existsSync}from"node:fs";
import{tmpdir}from"node:os";
import{fileURLToPath}from"node:url";
import{dirname,join}from"node:path";
import{runToolSyncV1}from"../../../../../../../../../../../../../../🔨️modules/🏃️process/🧰️tools/🟦️.ts";
import{planBuildGraphSelectionRetirementV1}from"../../../🪟️policy/🟦️.ts";
import{selectionRole}from"../../../🏷️names/🟦️.ts";
import closures from"../../../🧬️schema/🔣️.json";

const scan=await import(new URL("../../🔎️scan/🟦️.ts",import.meta.url).href) as typeof import("../../🔎️scan/🟦️.ts");
const roots:string[]=[],oracle=join(import.meta.dir,"🐍️.py"),schemaFile=fileURLToPath(new URL("../../../🧬️schema/🔣️.json",import.meta.url)),low=closures.definitions.Protocol.const.retirementSelection.lowWaterBytes,HOUR=3600000;
afterAll(()=>{for(const root of roots)rmSync(root,{recursive:true,force:true});});
const control=(cancelled=()=>false)=>({cancelled,progress:()=>{}});
const hex=(seed:number,length:number)=>Array.from({length},(_,i)=>"0123456789abcdef"[(seed*7+i*13+(seed>>3))%16]).join("");
const id=(seed:number)=>hex(seed+1,64);

type Spec={id:string;ageMs:number;publication:number;receipt:number;analysis:number[];progress:number[];optional:number;planned?:boolean;pinned?:boolean};
const filesOf=(spec:Spec)=>[
 {rel:"inference/selections/"+spec.id+"/inference/emoji-project-json.publication.json",bytes:spec.publication},
 {rel:"inference/selections/"+spec.id+"/inference/emoji-project-json.receipt.json",bytes:spec.receipt},
 ...spec.analysis.map((bytes,at)=>({rel:"inference/selections/"+spec.id+"/sa/"+hex(at,2)+"/"+hex(at+3,64)+".json.br",bytes})),
 ...spec.progress.map((bytes,at)=>({rel:"inference/progress/"+spec.id+"/"+hex(at+9,2)+".pack",bytes})),
 {rel:"inference/selections/"+spec.id+"/np/"+hex(spec.optional,24)+".json",bytes:spec.optional},
 {rel:"inference/selections/"+spec.id+"/members.jsonl",bytes:7}
].filter((row,at,all)=>all.findIndex(other=>other.rel===row.rel)===at);
/** 🧪️ An image root holding the given selections with every leaf aged like its selection, plus a live retirement intent for each planned one. */
function image(specs:readonly Spec[],now:number):string{
 const parent=process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir();mkdirSync(parent,{recursive:true});
 const root=mkdtempSync(join(realpathSync(parent),"selections-"));roots.push(root);
 for(const spec of specs){
  for(const row of filesOf(spec)){const path=join(root,...row.rel.split("/"));mkdirSync(dirname(path),{recursive:true});writeFileSync(path,Buffer.alloc(row.bytes,1));const at=(now-spec.ageMs)/1000;utimesSync(path,at,at);}
  if(spec.planned){mkdirSync(join(root,"retired"),{recursive:true});writeFileSync(join(root,"retired",spec.id+".json"),JSON.stringify({version:1,plan:{source:"inference/selections/"+spec.id+"/np"},committed:false}));}
 }
 return root;
}
function files(root:string):string[]{const out:string[]=[];const walk=(at:string)=>{for(const entry of readdirSync(join(root,at),{withFileTypes:true})){const name=at?at+"/"+entry.name:entry.name;if(entry.isDirectory())walk(name);else out.push(name);}};walk("");return out.sort();}
const noPins=Object.freeze({keys:new Set<string>(),sinceMs:undefined,groups:new Set<string>(),graceGroups:new Set<string>()});
const pinsOf=(specs:readonly Spec[])=>Object.freeze({...noPins,groups:new Set(specs.filter(spec=>spec.pinned).map(spec=>"selections/"+spec.id))});
const port=(busy:ReadonlySet<string>,taken:string[])=>({async hold<T>(_kind:"selection",identity:string,body:()=>Promise<T>){taken.push(identity);return busy.has(identity)?{held:false as const}:{held:true as const,value:await body()};}});
const run=(arguments_:string[])=>{const result=runToolSyncV1("python",["-I",oracle,...arguments_],{encoding:"utf8",maxBuffer:1<<26});expect(result.status,result.stderr).toBe(0);return JSON.parse(result.stdout);};
const specOf=(index:number,ageMs:number,extra:Partial<Spec>={}):Spec=>({id:id(index),ageMs,publication:1000+index,receipt:300+index,analysis:[200+index,100],progress:[400,50+index],optional:20+index,...extra});

test("the closure schema declares the member roles and the names classify every path like the independent model",()=>{
 const names=[
  "inference/selections/"+id(1)+"/inference/emoji-project-json.publication.json","inference/selections/"+id(1)+"/inference/test-cases.receipt.json",
  "inference/selections/"+id(1)+"/sa/ab/"+hex(4,64)+".json.br","inference/selections/"+id(1)+"/sa/ab/"+hex(4,64)+".json.br.123.tmp","inference/progress/"+id(1)+"/0f.pack","inference/progress/"+id(1)+"/0f.pack.tmp",
  "inference/progress/"+id(1)+"/0f.json","inference/selections/"+id(1)+"/np/"+hex(2,24)+".json","inference/contexts/"+id(1)+"/inference/emoji-project-json.publication.json","inference/emoji-project-json.publication.json"];
 const file=join(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir(),"selection-names-"+process.pid+".json");writeFileSync(file,JSON.stringify({names}));
 try{const expected=run([file,schemaFile,"roles"]) as string[];expect(names.map(name=>selectionRole(name)??(name.endsWith("/members.jsonl")?"index":"other"))).toEqual(expected);expect(expected.slice(0,6)).toEqual(["publication","receipt","analysis","analysis","progress","progress"]);expect(expected.slice(6)).toEqual(["other","other","other","other"]);}finally{rmSync(file,{force:true});}
 expect(closures.definitions.RetirementPlan.properties.members.items.properties.kind.enum).toEqual(expect.arrayContaining(["publication","receipt","analysis","progress"]));
});

test("a selection that a plan, a pin, a lease or its idle time references is never retired, the others go least recently written first down to the target, whole and with their progress scope",async()=>{
 const now=Date.now(),specs:Spec[]=[specOf(1,50*HOUR),specOf(2,40*HOUR,{planned:true}),specOf(3,30*HOUR),specOf(4,20*HOUR,{pinned:true}),specOf(5,10*HOUR),specOf(6,5*HOUR),specOf(7,30000)],root=image(specs,now),taken:string[]=[];
 const size=(spec:Spec)=>filesOf(spec).reduce((sum,row)=>sum+row.bytes,0),used=specs.reduce((sum,spec)=>sum+size(spec),0),target=used-size(specs[0]!)-size(specs[2]!)-1;
 const report=await scan.retireBuildGraphSelectionsLruV1(root,port(new Set([id(5)]),taken),control(),{targetBytes:target,now,pins:pinsOf(specs),exclude:["selections/"+id(6)]});
 expect(report).toMatchObject({usedBytes:used,targetBytes:target,retiredUnits:2,units:7,cancelled:false});
 expect(taken).toEqual([id(1),id(3),id(5)]);expect(report.busy).toBe(1);
 const left=files(root);
 for(const spec of specs){const gone=[id(1),id(3)].includes(spec.id);for(const row of filesOf(spec))expect(left.includes(row.rel)).toBe(!gone);if(gone){expect(existsSync(join(root,"inference","selections",spec.id))).toBe(false);expect(existsSync(join(root,"inference","progress",spec.id))).toBe(false);}}
 expect(report.retiredBytes).toBe(size(specs[0]!)+size(specs[2]!));expect(report.retiredFiles).toBe(filesOf(specs[0]!).length+filesOf(specs[2]!).length);
 expect(report.roles).toMatchObject({publication:specs[0]!.publication+specs[2]!.publication,receipt:specs[0]!.receipt+specs[2]!.receipt});
 expect(report.remainingBytes).toBe(used-report.retiredBytes);
});

test("a np record pinned by the newest generation, a pin since a live builder began and an unreadable plan keep their selections",async()=>{
 const now=Date.now(),specs:Spec[]=[specOf(11,40*HOUR),specOf(12,30*HOUR),specOf(13,20*HOUR)],root=image(specs,now);
 const keyed=Object.freeze({...noPins,keys:new Set(["np/"+hex(specs[0]!.optional,24)+".json"])});
 const first=await scan.retireBuildGraphSelectionsLruV1(root,port(new Set(),[]),control(),{targetBytes:0,now,pins:keyed});
 expect(first.retiredUnits).toBe(2);expect(existsSync(join(root,"inference","selections",id(11)))).toBe(true);
 const since=await scan.retireBuildGraphSelectionsLruV1(root,port(new Set(),[]),control(),{targetBytes:0,now,pins:Object.freeze({...noPins,sinceMs:now-100*HOUR})});
 expect(since).toMatchObject({retiredUnits:0,referenced:1});
 mkdirSync(join(root,"retired"),{recursive:true});writeFileSync(join(root,"retired",hex(5,64)+".json"),"{");
 const unreadable=await scan.retireBuildGraphSelectionsLruV1(root,port(new Set(),[]),control(),{targetBytes:0,now,pins:noPins});
 expect(unreadable).toMatchObject({retiredUnits:0,referenced:1});expect(existsSync(join(root,"inference","selections",id(11)))).toBe(true);
});

test("a live in-flight pin of the process keeps its selection and a released one does not",async()=>{
 const now=Date.now(),specs:Spec[]=[specOf(21,40*HOUR),specOf(22,30*HOUR)],root=image(specs,now),release=scan.pinInflightOptionalGroupV1(root,"selections/"+id(21));
 const held=await scan.retireBuildGraphSelectionsLruV1(root,port(new Set(),[]),control(),{targetBytes:0,now});
 expect(held).toMatchObject({retiredUnits:1,referenced:1});expect(existsSync(join(root,"inference","selections",id(21)))).toBe(true);
 release();
 const freed=await scan.retireBuildGraphSelectionsLruV1(root,port(new Set(),[]),control(),{targetBytes:0,now});
 expect(freed).toMatchObject({retiredUnits:1,referenced:0,remainingBytes:0});
});

test("a dry run plans without a writer or a removal, a pass within the target does nothing and a cancelled pass stops before the next selection",async()=>{
 const now=Date.now(),specs:Spec[]=[specOf(31,40*HOUR),specOf(32,30*HOUR),specOf(33,20*HOUR)],root=image(specs,now),before=files(root),taken:string[]=[];
 const plan=await scan.retireBuildGraphSelectionsLruV1(root,port(new Set(),taken),control(),{targetBytes:0,dryRun:true,now,pins:noPins});
 expect(plan).toMatchObject({retiredUnits:3,retiredFiles:0,remainingBytes:0});expect(plan.retiredBytes).toBe(plan.usedBytes);expect(taken).toEqual([]);expect(files(root)).toEqual(before);
 const within=await scan.retireBuildGraphSelectionsLruV1(root,port(new Set(),taken),control(),{now,pins:noPins});
 expect(within).toMatchObject({targetBytes:low,retiredUnits:0});expect(taken).toEqual([]);
 const released={count:0},cut=await scan.retireBuildGraphSelectionsLruV1(root,{async hold<T>(_kind:"selection",_identity:string,body:()=>Promise<T>){const value=await body();released.count++;return{held:true as const,value};}},control(()=>released.count>0),{targetBytes:0,now,pins:noPins});
 expect(cut).toMatchObject({retiredUnits:1,cancelled:true});
 await expect(scan.retireBuildGraphSelectionsLruV1(root,port(new Set(),[]),control(),{targetBytes:-1})).rejects.toThrow("exact-selection-target-bytes-required");
 const stopped=await scan.retireBuildGraphSelectionsLruV1(root,port(new Set(),[]),control(()=>true),{targetBytes:0,now,pins:noPins});
 expect(stopped).toMatchObject({cancelled:true,retiredFiles:0});
});

test("the planner rejects an open plan and a repeated identity",()=>{
 expect(()=>planBuildGraphSelectionRetirementV1({targetBytes:0,units:[{identity:"x",bytes:1,newestMs:1,references:[]}]})).toThrow("closed-selection-retirement-plan-required");
 expect(()=>planBuildGraphSelectionRetirementV1({targetBytes:0,units:[{identity:id(1),bytes:1,newestMs:1,references:["hold"]}]})).toThrow("closed-selection-retirement-plan-required");
 expect(()=>planBuildGraphSelectionRetirementV1({targetBytes:0,units:[{identity:id(1),bytes:1,newestMs:1,references:[]},{identity:id(1),bytes:2,newestMs:2,references:[]}]})).toThrow("unique-selection-identity-required");
 expect(planBuildGraphSelectionRetirementV1({targetBytes:6,units:[{identity:id(2),bytes:1,newestMs:2,references:[]},{identity:id(1),bytes:1,newestMs:2,references:[]},{identity:id(3),bytes:5,newestMs:1,references:["lease"]}]})).toEqual([[id(1),id(2)].sort()[0]]);
});

test("the retired selections, the remaining bytes and the bytes per member role equal the independent Python model on 60 seeded images",async()=>{
 const now=Math.floor(Date.now()/1000)*1000,cases:unknown[]=[],actual:unknown[]=[];let seed=29;const random=(n:number)=>{seed=(seed*1103515245+12345)%2147483648;return seed%n;};
 for(let index=0;index<60;index++){
  const count=1+random(6),specs:Spec[]=[],busy=new Set<string>(),exclude:string[]=[];
  for(let at=0;at<count;at++){const spec=specOf(index*8+at+100,random(4)===0?1000*random(500):HOUR+random(60)*HOUR,{publication:random(3000),receipt:random(500),analysis:Array.from({length:random(4)},()=>1+random(900)),progress:Array.from({length:random(3)},()=>1+random(700)),optional:1+random(400),planned:random(6)===0,pinned:random(6)===0});specs.push(spec);if(random(6)===0)busy.add(spec.id);if(random(8)===0)exclude.push("selections/"+spec.id);}
  const total=specs.reduce((sum,spec)=>sum+filesOf(spec).reduce((s,row)=>s+row.bytes,0),0),targetBytes=random(Math.max(1,total)),root=image(specs,now);
  const report=await scan.retireBuildGraphSelectionsLruV1(root,port(busy,[]),control(),{targetBytes,exclude,now,pins:pinsOf(specs)});
  const left=new Set(files(root)),retired=specs.filter(spec=>filesOf(spec).every(row=>!left.has(row.rel))).map(spec=>spec.id).sort();
  cases.push({targetBytes,now,protectedMs:600000,units:specs.map(spec=>({id:spec.id,newest:now-spec.ageMs,pinned:!!spec.pinned,planned:!!spec.planned,busy:busy.has(spec.id),excluded:exclude.includes("selections/"+spec.id),files:filesOf(spec)}))});
  actual.push({retired,remaining:report.remainingBytes,roles:Object.fromEntries(Object.entries(report.roles).filter(([,bytes])=>bytes>0).sort())});
  rmSync(root,{recursive:true,force:true});
 }
 const file=join(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir(),"selection-cases-"+process.pid+".json");writeFileSync(file,JSON.stringify({cases}));
 try{expect(actual).toEqual(run([file,schemaFile]));}finally{rmSync(file,{force:true});}
},120000);
