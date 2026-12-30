import {expect,test} from "bun:test";
import Ajv from "ajv";
import {createHash} from "node:crypto";
import {mkdirSync,mkdtempSync,readFileSync,readdirSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {componentScansV1,describeComponentProductV1,keepComponentProductV1,lookupComponentProductV1,type ComponentBuildV1} from "../🟦️.ts";
import {cargoProvenanceMerkleRootV1,cargoProvenanceRowsDigestV1} from "../../🧾️receipt/🟦️.ts";
import {componentProvenanceFromClosureV1} from "../../🧩️component-pass/🟦️.ts";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import corpus from "./🧫️fixtures/🔣️.json" with {type:"json"};

const tree=corpus.tree as Record<string,string>;
const sha=(text:string)=>createHash("sha256").update(text).digest("hex");
const write=(root:string,files:Readonly<Record<string,string>>)=>{for(const [file,text] of Object.entries(files)){mkdirSync(dirname(join(root,file)),{recursive:true});writeFileSync(join(root,file),text);}};
const scratch=async(run:(folder:string)=>Promise<void>):Promise<void>=>{const folder=mkdtempSync(join(tmpdir(),"semio-component-"));try{await run(folder);}finally{rmSync(folder,{recursive:true,force:true});}};
const units=(root:string,feature="std")=>[`["path+file://${encodeURI(root)}/plugin/draw#draw@0.1.0","draw","cdylib","wasm32-wasip2",["${feature}"]]`];
const build:ComponentBuildV1={units:[],package:"draw",manifest:"plugin/draw/Cargo.toml",target:"wasm32-wasip2",profile:"wasm-dev",mode:"prototype",toolchain:"nightly-1",environment:{}};
const leaves=[sha("unit")];
const provenance={root:cargoProvenanceMerkleRootV1(leaves),leaves,sourceTreeDigest:cargoProvenanceRowsDigestV1(corpus.sources.map(path=>[path,sha(tree[path]!)])),sources:corpus.sources.map(path=>[path,sha(tree[path]!)] as const),units:1};
const scansOf=(root:string,folder:string,text:string)=>{write(folder,{"unit/run/stdout":text});return componentScansV1(root,[{package:"draw",directory:join(root,"plugin/draw"),outDirectory:join(folder,"unit/out")}]);};
const entryOf=(store:string)=>join(store,readdirSync(store)[0]!);
const stored=async(folder:string)=>{
 const store=join(folder,"store"),first=join(folder,"cut-a");
 write(first,tree);write(folder,{"out/draw.wasm":"component bytes"});
 const kept=await keepComponentProductV1(store,first,{...build,units:units(first)},join(folder,"out/draw.wasm"),provenance,await scansOf(first,folder,corpus.watched));
 expect(kept.kept).toBe(true);
 return {store,first,key:(kept as {key:string}).key};
};

for(const one of corpus.cases as readonly {name:string;hit?:boolean;names?:string;write?:Record<string,string>;remove?:string[];build?:Partial<ComponentBuildV1>;feature?:string}[]){
 test(one.name,()=>scratch(async folder=>{
  const {store}=await stored(folder),second=join(folder,"cut-b");
  write(second,{...tree,...one.write});for(const path of one.remove??[])rmSync(join(second,path));
  const found=await lookupComponentProductV1(store,second,{...build,units:units(second,one.feature),...one.build});
  if(one.hit){
   expect(found.hit).toBe(true);
   if(found.hit){expect(readFileSync(found.wasm,"utf8")).toBe("component bytes");expect(found.provenance).toEqual(provenance as never);}
  }else expect(found).toEqual({hit:false,reason:"changed",name:one.names!});
 }));
}

test("a damaged stored component is a miss",()=>scratch(async folder=>{
 const {store,first}=await stored(folder),entry=entryOf(store);
 writeFileSync(join(entry,"files","component.wasm"),"component bytez");
 const found=await lookupComponentProductV1(store,first,{...build,units:units(first)});
 expect(found).toEqual({hit:false,reason:"damaged",name:"component.wasm"});
 expect(describeComponentProductV1("en","draw",found)).toBe("[component-product] draw: compiling, the stored component.wasm is damaged");
 expect(describeComponentProductV1("de","draw",found)).toContain("beschädigt");
}));

test("a provenance that no longer adds up is a miss",()=>scratch(async folder=>{
 const {store,first}=await stored(folder),receipt=join(entryOf(store),"receipt.json"),value=JSON.parse(readFileSync(receipt,"utf8"));
 value.meta.provenance.root=sha("forged");writeFileSync(receipt,JSON.stringify(value));
 expect(await lookupComponentProductV1(store,first,{...build,units:units(first)})).toEqual({hit:false,reason:"damaged",name:"provenance"});
}));

test("a build script without a recorded output stores nothing and names its package",()=>scratch(async folder=>{
 const first=join(folder,"cut-a");write(first,tree);write(folder,{"out/draw.wasm":"component bytes"});
 const scans=await componentScansV1(first,[{package:"draw",directory:join(first,"plugin/draw"),outDirectory:join(folder,"gone/out")}]);
 expect(await keepComponentProductV1(join(folder,"store"),first,build,join(folder,"out/draw.wasm"),provenance,scans)).toEqual({kept:false,reason:"unscanned",name:"draw"});
 expect(await lookupComponentProductV1(join(folder,"store"),first,build)).toEqual({hit:false,reason:"unknown"});
}));

test("the output record of an older Cargo layout is read too",()=>scratch(async folder=>{
 const first=join(folder,"cut-a");write(first,tree);write(folder,{"unit/output":corpus.watched});
 expect((await componentScansV1(first,[{package:"draw",directory:join(first,"plugin/draw"),outDirectory:join(folder,"unit/out")}])).folders).toEqual(["plugin/draw/icons"]);
}));

test("a silent build script is watched by its whole package folder",()=>scratch(async folder=>{
 const first=join(folder,"cut-a");write(first,tree);
 expect(await scansOf(first,folder,"cargo:rustc-cfg=x\n")).toEqual({folders:["plugin/draw"],files:[],absent:[],undetermined:[]});
}));

test("a source changed after the compile is not stored",()=>scratch(async folder=>{
 const first=join(folder,"cut-a");write(first,{...tree,"draw/lib.rs":"pub mod shapes; // edited\n"});write(folder,{"out/draw.wasm":"component bytes"});
 expect(await keepComponentProductV1(join(folder,"store"),first,build,join(folder,"out/draw.wasm"),provenance,await scansOf(first,folder,""))).toEqual({kept:false,reason:"moved",name:"draw/lib.rs"});
}));

test("the stored provenance is accepted by an independent schema validator",()=>scratch(async folder=>{
 const {store}=await stored(folder),value=JSON.parse(readFileSync(join(entryOf(store),"receipt.json"),"utf8"));
 const validate=new Ajv({strict:false}).compile({definitions:schema.definitions,$ref:"#/definitions/Meta"});
 expect(validate(value.meta)).toBe(true);
}));

const closureOf=(reused:readonly string[])=>{
 const {compiled}=corpus.closure,rows=(paths:readonly string[])=>paths.map(path=>[path,sha(tree[path]!)] as const);
 const units=[compiled.unit,corpus.closure.reused.unit];
 return componentProvenanceFromClosureV1(new Set(units),new Map(units.map(unit=>[unit,sha(unit)])),new Map([[compiled.unit,rows(compiled.sources)],[corpus.closure.reused.unit,rows(reused)]]));
};

test("a closure with a reused unit that names no source has no provenance",()=>{
 expect(()=>closureOf([])).toThrow(corpus.closure.reused.unit);
});

test("a change of a source of a reused unit is a miss",()=>scratch(async folder=>{
 const first=join(folder,"cut-a"),second=join(folder,"cut-b"),store=join(folder,"store");
 write(first,tree);write(folder,{"out/draw.wasm":"component bytes"});write(second,{...tree,...corpus.closure.changed});
 expect((await keepComponentProductV1(store,first,{...build,units:units(first)},join(folder,"out/draw.wasm"),closureOf(corpus.closure.reused.sources),await scansOf(first,folder,""))).kept).toBe(true);
 expect((await lookupComponentProductV1(store,first,{...build,units:units(first)})).hit).toBe(true);
 expect(await lookupComponentProductV1(store,second,{...build,units:units(second)})).toEqual({hit:false,reason:"changed",name:Object.keys(corpus.closure.changed)[0]!});
}));
