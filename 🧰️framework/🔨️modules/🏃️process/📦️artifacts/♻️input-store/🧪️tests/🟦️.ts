import {expect,test} from "bun:test";
import {createHash} from "node:crypto";
import {mkdirSync,mkdtempSync,readFileSync,readdirSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {inputKeyV1,inputManifestsV1,inputManifestV1,keepInputProductV1,lookupInputProductV1} from "../🟦️.ts";
import corpus from "./🧫️fixtures/🔣️.json" with {type:"json"};

const sha=(text:string)=>createHash("sha256").update(text).digest("hex");
const write=(root:string,files:Readonly<Record<string,string>>)=>{for(const [file,text] of Object.entries(files)){mkdirSync(dirname(join(root,file)),{recursive:true});writeFileSync(join(root,file),text);}};
const scratch=async(run:(folder:string)=>Promise<void>):Promise<void>=>{const folder=mkdtempSync(join(tmpdir(),"semio-inputs-"));try{await run(folder);}finally{rmSync(folder,{recursive:true,force:true});}};
const manifest=(root:string,tree:Readonly<Record<string,string>>,facts:Readonly<Record<string,string>>={})=>inputManifestV1({root,product:{kind:"wasm-web",owner:"engine",mode:"prototype",name:"engine"},sources:corpus.sources.map(path=>({path:join(root,path),digest:sha(tree[path]!)})),facts:{profile:"prototype",target:`${root}/target`,...facts}});

for(const one of corpus.cases){
 test(one.name,()=>scratch(async folder=>{
  const store=join(folder,"store"),first=join(folder,"cut-a"),second=join(folder,"cut-b"),changed={...corpus.tree,...one.change};
  write(first,corpus.tree);write(second,changed);write(folder,{"out/engine.wasm":"wasm bytes","out/snippets/a.js":"js"});
  const built=await manifest(first,corpus.tree);
  expect(await lookupInputProductV1(store,built)).toMatchObject({hit:false,reason:"unknown"});
  await keepInputProductV1(store,built,new Map([["engine.wasm",join(folder,"out/engine.wasm")],["snippets/a.js",join(folder,"out/snippets/a.js")]]),{proven:2});
  const wanted=await manifest(second,changed,one.facts as Record<string,string>),found=await lookupInputProductV1(store,wanted);
  expect(found.hit).toBe(one.hit);
  if(found.hit){
   expect([...found.files].map(([name,path])=>[name,readFileSync(path,"utf8")])).toEqual([["engine.wasm","wasm bytes"],["snippets/a.js","js"]]);
   expect(found.meta).toEqual({proven:2});
  }else expect(found).toMatchObject({reason:"changed",name:(one as {names:string}).names});
 }));
}

test("the key is the sha256 of the manifest rows and holds no root path",()=>scratch(async folder=>{
 write(folder,corpus.tree);
 const built=await manifest(folder,corpus.tree);
 expect(JSON.stringify(built)).not.toContain(folder);
 const rows=[1,"wasm-web","engine","prototype","engine",built.files.map(file=>[file.path,file.sha256]),built.facts.map(fact=>[fact.name,fact.value])];
 expect(inputKeyV1(built)).toBe(new Bun.CryptoHasher("sha256").update(JSON.stringify(rows)).digest("hex"));
 expect(built.files.map(file=>file.path)).toEqual(["Cargo.lock","engine/Cargo.toml","engine/src/lib.rs","engine/src/paint.rs","rust-toolchain.toml"]);
}));

test("a damaged product is a miss",()=>scratch(async folder=>{
 const store=join(folder,"store");
 write(folder,{...corpus.tree,"out/engine.wasm":"wasm bytes"});
 const built=await manifest(folder,corpus.tree);
 await keepInputProductV1(store,built,new Map([["engine.wasm",join(folder,"out/engine.wasm")]]),{});
 writeFileSync(join(store,readdirSync(store)[0]!,"files","engine.wasm"),"wasm byteZ");
 expect(await lookupInputProductV1(store,built)).toMatchObject({hit:false,reason:"damaged",name:"engine.wasm"});
}));

test("only the newest three entries of one product stay",()=>scratch(async folder=>{
 const store=join(folder,"store");
 write(folder,{...corpus.tree,"out/engine.wasm":"wasm bytes"});
 for(const profile of ["a","b","c","d","e","f"])await keepInputProductV1(store,await manifest(folder,corpus.tree,{profile}),new Map([["engine.wasm",join(folder,"out/engine.wasm")]]),{});
 expect(readdirSync(store).length).toBe(3);
 const held=await inputManifestsV1(store,(await manifest(folder,corpus.tree)).product);
 expect(held.map(one=>one.facts.find(fact=>fact.name==="profile")!.value)).toEqual(["f","e","d"]);
}));
