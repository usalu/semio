import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {existsSync,mkdirSync,mkdtempSync,readFileSync,readlinkSync,realpathSync,renameSync,rmSync,symlinkSync,writeFileSync} from "node:fs";
import {join} from "node:path";
import {captureCheckoutSnapshotV1,checkoutSnapshotBaseV1,checkoutSnapshotProtocolV1,observeCheckoutSourceDigestV1,withCheckoutSnapshotV1,withExistingCheckoutSnapshotV1} from "../🟦️.ts";
import fixture from "./portable-bindings.json" with {type:"json"};

test("an ordinary capture can reuse an exact immutable checkout held by a reader",async()=>{
 const output=process.env.SEMIO_TEST_ARTIFACT_DIR;
 if(!output)throw Error("Ticket output required");
 const base=realpathSync(mkdtempSync(join(output,"held-"))),workspace=join(base,"live"),previous=process.env.SEMIO_LAND_CACHE;
 process.env.SEMIO_LAND_CACHE=base;
 try{
  using db=new Database(":memory:");
  const oracle=db.query<{matches:number},[string,string]>("SELECT ?1=?2 AS matches");
  mkdirSync(workspace);
  writeFileSync(join(workspace,"source"),fixture.files.source);
  const request={workspace,entries:["source"],settle:false as const,observation:{settleMilliseconds:0}};
  const first=await captureCheckoutSnapshotV1(request);
  await withExistingCheckoutSnapshotV1(workspace,first.root,new AbortController().signal,async held=>{
   const state=join(held.root,checkoutSnapshotProtocolV1().stateDirectory);
   mkdirSync(state);
   writeFileSync(join(state,"active"),fixture.files.fixture);
   const next=await captureCheckoutSnapshotV1({...request,signal:AbortSignal.timeout(3000)});
   expect(next.reused).toBe(true);
   expect(next.root).toBe(held.root);
   expect(next.digest).toBe(held.digest);
   expect(oracle.get(readFileSync(join(next.root,"source"),"utf8"),fixture.files.source)?.matches).toBe(1);
  });
  const moved=join(base,"moved");
  renameSync(first.root,moved);
  symlinkSync(moved,first.root,"dir");
  await expect(captureCheckoutSnapshotV1(request)).rejects.toThrow();
  expect(realpathSync(first.root)).toBe(moved);
 }finally{
  if(previous===undefined)delete process.env.SEMIO_LAND_CACHE;else process.env.SEMIO_LAND_CACHE=previous;
  rmSync(base,{recursive:true,force:true});
 }
});

test("portable checkout omits only the proved local dependency binding",async()=>{
 const output=process.env.SEMIO_TEST_ARTIFACT_DIR;
 if(!output)throw Error("Ticket output required");
 const base=realpathSync(mkdtempSync(join(output,"port-")));
 const previous=process.env.SEMIO_LAND_CACHE;
 process.env.SEMIO_LAND_CACHE=base;
 for(const name of ["deps-1","deps-2"])mkdirSync(join(base,name));
 try{
  using db=new Database(":memory:");
  const oracle=db.query<{matches:number},[string,string]>("SELECT ?1=?2 AS matches");
  let digest:string|undefined;
  for(const row of fixture.cases){
   const workspace=join(base,row.worker),source=join(workspace,"src"),binding=join(workspace,"node_modules");
   mkdirSync(source,{recursive:true});
   mkdirSync(join(source,"fixture"));
   writeFileSync(join(source,"source"),fixture.files.source);
   writeFileSync(join(source,"fixture","owned"),fixture.files.fixture);
   symlinkSync(join(base,row.actual),binding,"dir");
   symlinkSync("fixture",join(source,"node_modules"),"dir");
   expect(Boolean(oracle.get(row.bound,row.actual)?.matches)).toBe(row.matches);
   const environment={...process.env,SEMIO_LANGUAGE:"en"},portableDependencyBindings=new Map([[binding,join(base,row.bound)]]);
   const observed=await observeCheckoutSourceDigestV1({workspace,entries:["src"],environment,portableDependencyBindings,observation:{settleMilliseconds:0}});
   expect(existsSync(checkoutSnapshotBaseV1(workspace,environment))).toBe(false);
   if(digest!==undefined)expect(observed===digest).toBe(row.matches);
   let bindingScope=false;
   const run=withCheckoutSnapshotV1({workspace,entries:["src"],environment,settle:false,...digest===undefined?{}:{expectedDigest:digest},guardWrite:()=>expect(bindingScope).toBe(true)},async snapshot=>{
    expect(bindingScope).toBe(false);
    expect(existsSync(join(snapshot.root,"node_modules"))).toBe(false);
    expect(readlinkSync(join(snapshot.root,"src","node_modules"))).toBe("fixture");
    await withExistingCheckoutSnapshotV1(workspace,snapshot.root,new AbortController().signal,async held=>{
     expect(held.portableDependencyBindings).toBe(true);
    });
    return snapshot.digest;
   },async capture=>{
    bindingScope=true;
    try{return await capture(portableDependencyBindings,new AbortController().signal);}
    finally{bindingScope=false;}
   });
   if(row.matches){const cut=await run;digest??=cut;expect(cut).toBe(observed);expect(cut).toBe(digest);}
   else await expect(run).rejects.toThrow("process.build.exact-checkout-generation-required");
  }
 }finally{
  if(previous===undefined)delete process.env.SEMIO_LAND_CACHE;else process.env.SEMIO_LAND_CACHE=previous;
  rmSync(base,{recursive:true,force:true});
 }
},30_000);

test("portable checkout identity excludes a real directory owned entirely by the declared cache",async()=>{
 const output=process.env.SEMIO_TEST_ARTIFACT_DIR;
 if(!output)throw Error("Ticket output required");
 const base=realpathSync(mkdtempSync(join(output,"cache-"))),environment={...process.env,SEMIO_LANGUAGE:"en",SEMIO_LAND_CACHE:base};
 try{
  using db=new Database(":memory:");
  const oracle=db.query<{generated:number},[string]>("SELECT NOT EXISTS(SELECT 1 FROM json_each(?1) WHERE value <> '.vite') AS generated");
  let baseline:string|undefined;
  for(const row of fixture.generatedCaches){
   const workspace=join(base,row.worker),source=join(workspace,"src"),dependency=join(source,"node_modules");
   mkdirSync(source,{recursive:true});
   writeFileSync(join(source,"source"),fixture.files.source);
   if(row.present)mkdirSync(dependency);
   for(const entry of row.entries)mkdirSync(join(dependency,entry));
   expect(Boolean(oracle.get(JSON.stringify(row.entries))?.generated)).toBe(row.matches);
   const request={workspace,entries:["src"],environment,portableDependencyBindings:new Map<string,string>(),observation:{settleMilliseconds:0}};
   const observed=await observeCheckoutSourceDigestV1(request);
   baseline??=observed;
   expect(observed===baseline).toBe(row.matches);
   const cut=await captureCheckoutSnapshotV1({...request,settle:false});
   expect(cut.digest).toBe(observed);
   expect(cut.links).toBe(row.matches?0:1);
  }
 }finally{rmSync(base,{recursive:true,force:true});}
},30_000);

test("generated directory selection agrees with the independent suffix oracle",async()=>{
 const output=process.env.SEMIO_TEST_ARTIFACT_DIR;
 if(!output)throw Error("Ticket output required");
 const base=realpathSync(mkdtempSync(join(output,"gen-"))),workspace=join(base,"live");
 const environment={...process.env,SEMIO_LANGUAGE:"en",SEMIO_LAND_CACHE:base};
 try{
  using db=new Database(":memory:");
  const oracle=db.query<{matches:number},[string,string]>(`SELECT EXISTS(
   SELECT 1 FROM json_each(?1) AS shape WHERE json_array_length(shape.value)<=json_array_length(?2)
    AND NOT EXISTS(SELECT 1 FROM json_each(shape.value) AS part WHERE part.value<>'*'
     AND part.value<>json_extract(?2,'$['||(json_array_length(?2)-json_array_length(shape.value)+part.key)||']'))
  ) AS matches`);
  const shapes=JSON.stringify(checkoutSnapshotProtocolV1().generatedOutputDirectories);
  for(const row of fixture.generatedOutputs){
   expect(Boolean(oracle.get(shapes,JSON.stringify(row.path))?.matches)).toBe(row.omitted);
   const directory=join(workspace,...row.path);
   mkdirSync(directory,{recursive:true});
   writeFileSync(join(directory,"proof"),fixture.files.source);
  }
  const request={workspace,entries:["src"],environment,settle:false as const,observation:{settleMilliseconds:0}};
  const lean=await captureCheckoutSnapshotV1({...request,omitGeneratedOutputs:true});
  const full=await captureCheckoutSnapshotV1(request);
  for(const row of fixture.generatedOutputs){
   expect(existsSync(join(lean.root,...row.path,"proof"))).toBe(!row.omitted);
   expect(existsSync(join(full.root,...row.path,"proof"))).toBe(true);
  }
 }finally{rmSync(base,{recursive:true,force:true});}
},30_000);
