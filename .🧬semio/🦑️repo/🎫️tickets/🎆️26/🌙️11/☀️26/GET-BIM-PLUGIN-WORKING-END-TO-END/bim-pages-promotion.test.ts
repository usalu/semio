import { expect,test } from "bun:test";
import { Database } from "bun:sqlite";
import { join } from "node:path";
import { readFile } from "node:fs/promises";
import { ifcScopeEvidencePathV1 } from "./bim-ifc-scope-evidence.ts";
import { promoteReviewedBimPagesV1, verifySelectedBimSourceScopeV1 } from "./bim-pages-promotion.ts";
import vectors from "./bim-pages-promotion.vectors.json";

const root=join(import.meta.dirname,"🗑️generated"),checkout=join(root,"checkout"),baseline=join(root,"baseline.json");
const encode=(value:unknown)=>Buffer.from(JSON.stringify(value));
const sha=(bytes:Uint8Array)=>Bun.SHA256.hash(bytes,"hex");
const candidatePin="a".repeat(64),baselinePin="b".repeat(64),sourcePin="e".repeat(64);
const kinds=["browser","visual","speed","upgrade"] as const;

for(const row of vectors)test("BIM Pages promotion "+row.name,async()=>{
  using database=new Database(":memory:");
  const oracle=database.query(`select case when ?1 in ('visual','speed','bundle','native','source','missing','ifc-missing') then '[]' when ?1 in ('check','native-stale','ifc-stale') or ?2='check' then '[false]' else '[false,true]' end as steps`)
    .get("changed" in row?row.changed:"valid",row.mode) as {steps:string};
  expect(JSON.parse(oracle.steps)).toEqual(row.expected);
  const bytes=new Map<string,Buffer>();
  const proof=(kind:string)=>{
    const path=join(root,"fixtures",kind+".json"),data=encode({kind});
    bytes.set(path,data);
    return {path,pin:sha(data)};
  };
  const changed="changed" in row?row.changed:undefined;
  const buildPath=join(root,"fixtures","build.json"),buildBytes=encode({candidateReceipt:sourcePin});
  const build={path:buildPath,pin:sha(buildBytes)};
  bytes.set(buildPath,buildBytes);
  const mountedDxf=proof("mounted-dxf"),browser=proof("browser"),speed=proof("speed"),upgrade=proof("upgrade"),visual=proof("visual");
  const marker={schema:"semio.bim.pages-pending-review/v1",candidate:join(root,"candidate"),candidatePin,
    build,baseline,baselinePin,checkout,browser,speed,upgrade,sourcePin:changed==="source"?"f".repeat(64):sourcePin,
    mountedDxf:changed==="missing"?undefined:mountedDxf};
  const reviewPath=join(root,"bim-pending-review-test.json"),receipt=encode(marker);
  bytes.set(reviewPath,receipt);
  if(changed==="visual"||changed==="speed")bytes.set(join(root,"fixtures",changed+".json"),encode({kind:"wrong"}));
  const records={browser,visual,speed,upgrade},result:{path:string;sha256:string}={path:join(root,"bundle.json"),sha256:"c".repeat(64)};
  const calls:boolean[]=[];let scopeChecks=0;
  const job=promoteReviewedBimPagesV1({root,checkout,baseline,baselinePin,review:{path:reviewPath,pin:sha(receipt)},visual,apply:row.mode==="apply",
    signal:new AbortController().signal},{
      read:async path=>bytes.get(path),
      async verifyMountedDxf(source,pointer){
        expect(source).toBe(sourcePin);
        expect(pointer).toEqual(mountedDxf);
        if(changed==="native")throw Error("mounted DXF test failed");
      },
      async verifySourceScope(input){
        scopeChecks++;expect(input).toEqual({sourcePin,candidatePin,buildPin:build.pin,browser,signal:expect.any(AbortSignal)});
        if(changed==="ifc-missing"||changed==="ifc-stale"&&scopeChecks===2)throw Error("IFC evidence unavailable");
      },
      async assemble(inputs,source){expect(inputs).toEqual(records);expect(source).toBe(sourcePin);return result;},
      async verifyBundle(bundle){
        expect(bundle).toEqual(result);
        return Object.fromEntries(kinds.map(kind=>[kind,{path:records[kind].path,sha256:changed==="bundle"?"d".repeat(64):records[kind].pin}]));
      },
      async install(input){
        calls.push(input.apply);
        expect(input.bundle).toEqual(result);
        expect(input.build).toEqual(build);
        if(changed==="native-stale")bytes.delete(mountedDxf.path);
        if(changed==="check")throw Error("checkout changed");
        return {applied:input.apply};
      },
  });
  if("error" in row)await expect(job).rejects.toThrow();
  else expect((await job).report).toEqual({applied:row.mode==="apply"});
  expect(calls).toEqual(row.expected);
});

test("IFC geometry exact source name alone requires the IFC scope verifier",async()=>{
 const files=new Map<string,Buffer>(),ifc=encode({source:"ifc"}),standard=encode({source:"standard"}),schedule=encode({source:"schedule"});
 files.set(join(root,"bim-candidate-source-ifc-geometry-release.json"),ifc);files.set(join(root,"bim-candidate-source-release.json"),standard);files.set(join(root,"bim-candidate-source-schedule-outline-release.json"),schedule);
 const runtime={sourceCut:"3".repeat(64),componentSha256:"4".repeat(64),releaseSha256:"5".repeat(64)},browserBytes=encode({schema:"semio.bim.pages-browser-proof/v1",candidateSha256:candidatePin,...runtime});
 const browser={path:join(root,"fixtures","dispatch-browser.json"),pin:sha(browserBytes)};files.set(browser.path,browserBytes);
 const calls:any[]=[],signal=new AbortController().signal,read=async(path:string)=>files.get(path),verify=async(input:any,actualRead:any,options:any)=>{calls.push(input);expect(actualRead).toBe(read);expect(options).toEqual({expectedRuntime:runtime})};
 for(const source of [standard,schedule,ifc])await verifySelectedBimSourceScopeV1({root,sourcePin:sha(source),candidatePin,buildPin:"d".repeat(64),browser,signal},read,verify);
 expect(calls).toEqual([{root,sourcePin:sha(ifc),candidatePin,buildPin:"d".repeat(64),browser,signal}]);
 await expect(verifySelectedBimSourceScopeV1({root,sourcePin:"f".repeat(64),candidatePin,buildPin:"d".repeat(64),browser,signal},read,verify)).rejects.toThrow();
 files.set(join(root,"bim-candidate-source-release.json"),ifc);
 await expect(verifySelectedBimSourceScopeV1({root,sourcePin:sha(ifc),candidatePin,buildPin:"d".repeat(64),browser,signal},read,verify)).rejects.toThrow();
 expect(calls).toHaveLength(1);
});

test("production IFC verifier requires and rechecks all scoped proofs",async()=>{
 const shared={sourceCut:"4".repeat(64),componentSha256:"5".repeat(64),releaseSha256:sha(Buffer.from("release descriptor"))};
 const files=new Map<string,Buffer>(),source=encode({source:"ifc"}),buildBytes=encode({candidateReceipt:sha(source)});
 const browserPath=join(root,"fixtures","ifc-browser.json"),browserProof=encode({schema:"semio.bim.pages-browser-proof/v1",candidateSha256:candidatePin,...shared});
 const input={root,sourcePin:sha(source),candidatePin,buildPin:sha(buildBytes),browser:{path:browserPath,pin:sha(browserProof)},signal:new AbortController().signal};
 const read=async(path:string)=>{const bytes=files.get(path);if(bytes)return bytes;try{return await readFile(path)}catch(error){if((error as NodeJS.ErrnoException).code==="ENOENT")return undefined;throw error}};
 files.set(browserPath,browserProof);
 files.set(join(root,"bim-candidate-source-ifc-geometry-release.json"),source);
 await expect(verifySelectedBimSourceScopeV1(input,read)).rejects.toThrow("Missing IFC scope checkpoint");
 const [{browserSuiteIdentityV1},column,slab,section,wall,beam,opening,roof]=await Promise.all([
  import("./bim-browser-suite.mjs"),import("./bim-ifc-column-placement-proof.ts"),
  import("./bim-ifc-slab-placement-proof.ts"),import("./bim-section-pagination-proof.ts"),import("./bim-ifc-wall-body-proof.ts"), import("./bim-ifc-beam-body-proof.ts"),import("./bim-ifc-opening-body-proof.ts"), import("./bim-ifc-roof-body-proof.ts"),
 ]);
 const standard=(await browserSuiteIdentityV1({signal:input.signal,profile:"standard"})).manifest.files;
 const scopePaths={column:column.ifcColumnPlacementScopeFilesV1,slab:slab.ifcSlabPlacementScopeFilesV1,section:section.sectionScopeFilesV1,wall:wall.ifcWallBodyScopeFilesV1,beam:beam.ifcBeamBodyScopeFilesV1,opening:opening.ifcOpeningBodyScopeFilesV1,roof:roof.ifcRoofBodyScopeFilesV1};
 const pointer=async(kind:"column"|"slab"|"section"|"wall"|"beam"|"opening"|"roof")=>{
  const name=kind==="section"?"section-pagination":kind==="wall"?"ifc-wall-body":kind==="beam"?"ifc-beam-body":kind==="opening"?"ifc-opening-body":kind==="roof"?"ifc-roof-body":"ifc-"+kind+"-placement",folder=join(root,"acceptance-"+kind),results=["en","de"].map(language=>({language,...(kind==="column"?{columns:4,skipped:2}:kind==="slab"?{slabs:2}:kind==="wall"?{walls:66,selected:"ifc-wall-1"}:kind==="beam"?{beams:1,id:"ifc-0000000000000000000012"}:kind==="opening"?{openings:1,id:"ifc-0000000000000000000300",offset:0.45}:kind==="roof"?{roofs:1,id:"ifc-0000000000000000000302",base:3}:{view:"section-view",targets:70})})),inputs=[...standard,...await Promise.all(scopePaths[kind].map(async path=>{const bytes=await readFile(join(import.meta.dirname,path));return {path,size:bytes.length,sha256:sha(bytes)}}))],browser=encode({component:shared.componentSha256,results}),suite=encode({version:1,files:inputs}),proof=encode({schema:"bim-"+name+"-scoped-proof/v1",sourcePin:input.sourcePin,candidatePin:input.candidatePin,buildPin:input.buildPin,...shared,inputs,results,scopeInputsSha256:sha(suite),browserResultSha256:sha(browser)}),path=join(folder,name+"-scoped-proof.json");
  files.set(path,proof);files.set(join(folder,name,name+"-result.json"),browser);files.set(join(folder,"pages-browser-suite.json"),suite);files.set(join(folder,"candidate.json"),encode({receiptSha256:candidatePin,release:"release descriptor"}));return {path,pin:sha(proof)};
 };
 const proofs={column:await pointer("column"),slab:await pointer("slab"),section:await pointer("section"),wall:await pointer("wall"),beam:await pointer("beam"),opening:await pointer("opening"),roof:await pointer("roof")};files.set(ifcScopeEvidencePathV1(input),encode({schema:"bim-ifc-scope-evidence/v1",sourcePin:input.sourcePin,candidatePin:input.candidatePin,buildPin:input.buildPin,proofs}));
 await expect(verifySelectedBimSourceScopeV1(input,read)).resolves.toBeUndefined();
 for(const field of ["sourceCut","componentSha256","releaseSha256"] as const){
  const substituted=encode({schema:"semio.bim.pages-browser-proof/v1",candidateSha256:candidatePin,...shared,[field]:"f".repeat(64)});
  files.set(browserPath,substituted);
  await expect(verifySelectedBimSourceScopeV1({...input,browser:{path:browserPath,pin:sha(substituted)}},read)).rejects.toThrow("different guarded browser runtime");
 }
 files.set(browserPath,browserProof);
 const slabResult=join(root,"acceptance-slab","ifc-slab-placement","ifc-slab-placement-result.json"),good=files.get(slabResult)!;
 files.set(slabResult,encode({tampered:true}));
 await expect(verifySelectedBimSourceScopeV1(input,read)).rejects.toThrow("Mounted IFC result differs from its pin");
 files.set(slabResult,good);
 const roofResult=join(root,"acceptance-roof","ifc-roof-body","ifc-roof-body-result.json");
 const pin=(name:string)=>{const path=join(root,"fixtures",name+".json"),bytes=encode({name});files.set(path,bytes);return {path,pin:sha(bytes)}};
 const build={path:join(root,"fixtures","ifc-build.json"),pin:input.buildPin};files.set(build.path,buildBytes);
 const mountedDxf=pin("ifc-dxf"),browser=input.browser,visual=pin("ifc-visual"),speed=pin("ifc-speed"),upgrade=pin("ifc-upgrade"),records={browser,visual,speed,upgrade};
 const pending=encode({schema:"semio.bim.pages-pending-review/v1",candidate:join(root,"candidate"),candidatePin,build,baseline,baselinePin,checkout,browser,speed,upgrade,sourcePin:input.sourcePin,mountedDxf}),reviewPath=join(root,"ifc-pending.json"),calls:boolean[]=[];files.set(reviewPath,pending);
 await expect(promoteReviewedBimPagesV1({root,checkout,baseline,baselinePin,review:{path:reviewPath,pin:sha(pending)},visual,apply:true,signal:input.signal},{
  read,verifyMountedDxf:async()=>{},verifySourceScope:async value=>verifySelectedBimSourceScopeV1({root,...value},read),
  assemble:async()=>({path:join(root,"ifc-bundle.json"),sha256:"c".repeat(64)}),verifyBundle:async()=>Object.fromEntries(kinds.map(kind=>[kind,{path:records[kind].path,sha256:records[kind].pin}])) as any,
  install:async value=>{calls.push(value.apply);if(!value.apply)files.set(roofResult,encode({tampered:true}));return {applied:value.apply}}
 })).rejects.toThrow("Mounted IFC result differs from its pin");expect(calls).toEqual([false]);
});

test("combined promotion requires its route verifier and rechecks it before apply",async()=>{
 const files=new Map<string,Buffer>(),put=(name:string,value:unknown)=>{const path=join(root,"fixtures",name+".json"),bytes=encode(value);files.set(path,bytes);return {path,pin:sha(bytes)}};
 const runtime={sourceCut:"1".repeat(64),componentSha256:"2".repeat(64),releaseSha256:"3".repeat(64)},browser=put("combined-browser",{schema:"semio.bim.pages-browser-proof/v1",candidateSha256:candidatePin,...runtime}),visual=put("combined-visual",{}),speed=put("combined-speed",{}),upgrade=put("combined-upgrade",{}),mountedDxf=put("combined-dxf",{}),build=put("combined-build",{candidateReceipt:sourcePin});
 const marker=put("combined-review",{schema:"semio.bim.pages-pending-review/v1",candidate:join(root,"candidate"),candidatePin,build,baseline,baselinePin,checkout,browser,speed,upgrade,sourcePin,mountedDxf});
 const calls:boolean[]=[], signal=new AbortController().signal, request={root,checkout,baseline,baselinePin,review:marker,visual,apply:true,signal,sourceIntent:"lturn-route-schedule" as const},records={browser,visual,speed,upgrade};
 const ports={read:async(path:string)=>files.get(path),verifyMountedDxf:async()=>{},verifySourceScope:async()=>{},assemble:async()=>({path:join(root,"bundle.json"),sha256:"c".repeat(64)}),verifyBundle:async()=>Object.fromEntries(kinds.map(kind=>[kind,{path:records[kind].path,sha256:records[kind].pin}])) as any,install:async(input:any)=>{calls.push(input.apply);return {} }};
 await expect(promoteReviewedBimPagesV1(request,ports)).rejects.toThrow();expect(calls).toEqual([]);
 let count=0;await expect(promoteReviewedBimPagesV1(request,{...ports,verifyScopedRoute:async(input:any,read:any,options:any)=>{count++;expect(input.sourcePin).toBe(sourcePin);expect(options.expectedRuntime).toEqual(runtime);if(count===2)throw Error("route changed")}})).rejects.toThrow("route changed");expect(calls).toEqual([false]);
});
