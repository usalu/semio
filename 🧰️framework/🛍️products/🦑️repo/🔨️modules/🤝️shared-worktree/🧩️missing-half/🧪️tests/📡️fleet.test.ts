/** 🧪️ The guard over a temporary tree and store: the 15:16 case from the journal to the placement. */
import{expect,test}from"bun:test";
import Ajv from "ajv";
import{mkdirSync,mkdtempSync,readFileSync,writeFileSync}from"node:fs";
import{tmpdir}from"node:os";
import{dirname,join}from"node:path";
import schema from "../🧬️schema/🔣️.json";
import fixture from "../🧫️fixtures/🔣️.json";
import{typescriptFactsV1 as facts}from"../🔌️adapters/🟦️.ts";
import{machineMessagesV1,placeV1,shaV1,sweepV1,tickV1,folderMemoryV1,folderStepV1,type FindingV1,type GuardWorldV1,type ListingV1,type SweepWorldV1}from"../🔌️adapters/📡️fleet/🟦️.ts";

const put=(base:string,path:string,text:string)=>{mkdirSync(dirname(join(base,path)),{recursive:true});writeFileSync(join(base,path),text);};

test("a half-sent change is found, attributed, staged, reported once and placed only on request",async()=>{
 const row=fixture.cases[2]!,home=mkdtempSync(join(tmpdir(),"mh-")),root=join(home,"live"),store=join(home,"store"),missing=row.expected[0]!,importer=row.changed[0]!;
 for(const[path,text]of Object.entries(row.files as unknown as Record<string,string>))put(root,path,text);
 let now=1_798_000_000_000;
 put(store,"v1/origins/g1-m01/segments/000000000001.jsonl",`${JSON.stringify({version:1,hlc:`${now}-000000-g1-m01`,operation:"put",path:importer,sha256:shaV1(row.files[importer as keyof typeof row.files]!),set:{id:"s",size:89}})}\n`);
 mkdirSync(join(store,"v1/origins/g1-m21"),{recursive:true});
 const held=row.candidates[1]!.text,reports:FindingV1[]=[];
 let author:string|undefined=held;
 const world:GuardWorldV1={root,store,state:join(home,"state"),facts,now:()=>now,
  ask:async origin=>origin==="g1-m01"&&author?{text:author,writtenMs:2}:{text:row.candidates[0]!.text,writtenMs:3},
  blocked:()=>({atMs:0,paths:[],reason:""}),loads:async()=>null,report:async(_,found)=>{reports.push(...found);}};
 expect(await tickV1(world,20_000)).toEqual([]);
 now+=30_000;
 const[finding]=await tickV1(world,20_000);
 expect(finding!.missing).toEqual(missing as FindingV1["missing"]);
 expect(finding!.put?.origin).toBe("g1-m01");
 expect(finding!.holder?.origin).toBe("g1-m01");
 expect(finding!.message.en).toContain("Sent by g1-m01");
 expect(finding!.message.de).toContain("Gesendet von g1-m01");
 const ajv=new Ajv({strict:false});ajv.addSchema(schema);
 expect(ajv.validate("semio:shared-worktree:missing-half:v1#/definitions/Record",JSON.parse(readFileSync(join(home,"state/report.json"),"utf8")))).toBe(true);
 await tickV1(world,20_000);
 expect(reports.length).toBe(1);
 expect(readFileSync(join(root,missing.path),"utf8")).not.toBe(held);
 author=`${held}// changed\n`;
 expect((await placeV1(world,finding!.key)).placed).toBe(false);
 author=held;
 expect((await placeV1(world,finding!.key)).placed).toBe(true);
 expect(readFileSync(join(root,missing.path),"utf8")).toBe(held);
 expect(await tickV1(world,20_000)).toEqual([]);
});

test("the slow pass counts what a receive-only worker never sent, in budgeted steps",async()=>{
 const home=mkdtempSync(join(tmpdir(),"mh-")),root=join(home,"live"),store=join(home,"store"),now=1_798_000_000_000,old=now-7_200_000;
 put(root,"🧰️framework/a.ts","live\n");
 put(store,"v1/origins/g1-m13/segments/000000000001.jsonl",`${JSON.stringify({version:1,hlc:`${old}-000000-g1-m13`,operation:"put",path:"🧰️framework/sent.ts"})}\n`);
 const file=(path:string,writtenMs:number)=>({path,bytes:9,writtenMs});
 const tree:Record<string,ListingV1>={
  "🧰️framework":{folder:"🧰️framework",files:[file("🧰️framework/sent.ts",old),file("🧰️framework/fresh.ts",now-60_000)],folders:["🧰️framework/sub"]},
  "✏️s":{folder:"✏️s",files:[],folders:[]},
  "🧰️framework/sub":{folder:"🧰️framework/sub",files:[file("🧰️framework/sub/lane.ts",old)],folders:[]}};
 const world:SweepWorldV1={root,store,state:join(home,"state"),now:()=>now,receiveOnly:async()=>true,list:async(_,folders)=>folders.map(folder=>tree[folder]!)};
 const first=await sweepV1(world,"g1-m13",2);
 expect([first.files.length,first.complete]).toEqual([0,false]);
 const second=await sweepV1(world,"g1-m13",2);
 expect(second.files.map(entry=>entry.path)).toEqual(["🧰️framework/sub/lane.ts"]);
 expect([second.receiveOnly,second.complete,second.lastPutMs]).toEqual([true,true,old]);
 const[only,held]=machineMessagesV1([second]);
 expect(only!.de).toContain("empfängt nur");
 expect(held!.en).toContain("holds 1 files");
});

test("a delete whose manifest has not arrived is found: the 18:41 case",async()=>{
 const home=mkdtempSync(join(tmpdir(),"mh-")),root=join(home,"live"),store=join(home,"store"),now=1_798_000_000_000;
 put(root,"w/Cargo.toml",'[workspace]\nmembers = ["tests/companion"]\n');
 put(store,"v1/origins/g1-m02/segments/000000000001.jsonl",`${JSON.stringify({version:1,hlc:`${now}-000000-g1-m02`,operation:"delete",path:"w/tests/companion/Cargo.toml"})}\n`);
 const world:GuardWorldV1={root,store,state:join(home,"state"),facts,now:()=>now,ask:async()=>undefined,blocked:()=>({atMs:0,paths:[],reason:""}),loads:async()=>null,report:async()=>{}};
 const[finding]=await tickV1(world,0);
 expect([finding!.missing.importer,finding!.missing.path,finding!.put?.origin]).toEqual(["w/Cargo.toml","w/tests/companion/Cargo.toml","g1-m02"]);
});

test("the folder step lists around a put and reports the folder that no journal knows",async()=>{
 const home=mkdtempSync(join(tmpdir(),"mh-")),root=join(home,"live"),store=join(home,"store");
 let now=1_798_000_000_000;
 put(root,"✏️s/examples/tree/a.rs","");
 put(store,"v1/origins/g1-m11/segments/000000000001.jsonl",`${JSON.stringify({version:1,hlc:`${now}-000000-g1-m11`,operation:"put",path:"✏️s/examples/tree/a.rs",sha256:"0"})}\n`);
 const world={root,store,state:join(home,"state"),now:()=>now,receiveOnly:async()=>false,list:async(_origin:string,folders:string[])=>folders.map(folder=>folder==="✏️s/examples"?{folder,files:[],folders:["✏️s/examples/tree","✏️s/examples/gallery"]}:folder==="✏️s/examples/gallery"?{folder,files:[{path:`${folder}/g.rs`,bytes:1,writtenMs:now}],folders:[]}:{folder,files:[],folders:[]})},memory=folderMemoryV1();
 expect(await folderStepV1(world,memory)).toEqual([]);
 now+=200_000;
 expect(await folderStepV1(world,memory)).toEqual([{origin:"g1-m11",path:"✏️s/examples/gallery",files:1}]);
});
