import {test,expect,mock} from "bun:test";
import {mkdtempSync,mkdirSync,realpathSync,writeFileSync,rmSync} from "node:fs";
import {join,resolve} from "node:path";
import {Database} from "bun:sqlite";
import fixture from "./release-source-lane.json";

test("frozen release cut is a verified source-cut authority beside the ordinary and playground cuts",async()=>{
 const output=process.env.SEMIO_TEST_ARTIFACT_DIR;if(!output)throw Error("Ticket artifacts required");
 const box=realpathSync(mkdtempSync(join(output,"release-lane-"))),root=join(box,"w"),old=process.env.SEMIO_LAND_CACHE;process.env.SEMIO_LAND_CACHE=join(box,"cache");mkdirSync(root);writeFileSync(join(root,"Cargo.toml"),fixture.manifest);
 const framework=resolve("🧰️framework/🔨️modules/🏃️process"),library=resolve("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library"),{captureCheckoutSnapshotV1}=await import(join(framework,"🏗️build/📸️checkout-snapshot/🟦️.ts")),routing=await import("@semio-tech/process/routing"),{createNativeBuildCallerCapabilitiesV1}=await import(join(library,"🏗️build/📥️caller/🟦️.ts"));
 const playground={version:1,sourceRoot:"/playground/cut",sourceDigest:"playground-digest"},sentinel=Object.freeze({});
 mock.module(join(library,"🎛️commands/🛠️dev/📸️cut/🟦️.ts"),()=>({requireOwnedPlaygroundSourceCutControlV1:(_invocation:unknown,value:unknown)=>{if(value!==sentinel)throw Error("Owned playground source cut required");return playground;}}));
 const {requireHeldSourceCutV1,sourceCutRequiredV1}=await import(join(library,"⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/🟦️.ts")),{withFrozenReleaseSourceLaneV1,requireFrozenReleaseSourceLaneV1}=await import("../🧊️release-lane/🟦️.ts"),{withOrdinaryDescriptorLaneV1}=await import("../📸️ordinary-lane/🟦️.ts");
 const db=new Database(":memory:");
 for(const row of fixture.requirements)expect(sourceCutRequiredV1(row.workspace,"sourceRoot" in row?row.sourceRoot:undefined),row.name).toBe(db.query<{required:number},[string,string|null]>("select (?2 is not null and rtrim(?2,'/')<>?1) required").get(row.workspace,"sourceRoot" in row?row.sourceRoot as string:null)!.required===1);
 try{
  const snapshot=await captureCheckoutSnapshotV1({workspace:root,entries:["Cargo.toml"]}),caps=createNativeBuildCallerCapabilitiesV1(root,["run","fixture:component"],"nx",{SEMIO_BUILD_MODE:"prototype"});
  await routing.withScriptProcessEnvelope(routing.createScriptProcessEnvelope({version:1,owner:"test:release-lane",maximumElapsedMilliseconds:20000},caps,Date.now()),async invocation=>{
   const control=routing.createIssuedResourceControlV1(invocation,"release-lane",0),child=routing.createRequestedIssuedResourceControlV1(control,0);
   let expired:unknown;
   await withFrozenReleaseSourceLaneV1(root,snapshot,invocation,control,async release=>{
    expired=release;
    await withOrdinaryDescriptorLaneV1(root,snapshot.root,snapshot.digest,invocation,control,async ordinary=>{
     const tokens:Record<string,unknown>={release,ordinary,playground:sentinel,forged:Object.freeze({})};
     const heldBy:Record<string,{sourceCutDigest:string;sourceRoot:string}>={release:{sourceCutDigest:snapshot.digest,sourceRoot:snapshot.root},ordinary:{sourceCutDigest:snapshot.digest,sourceRoot:snapshot.root},playground:{sourceCutDigest:playground.sourceDigest,sourceRoot:playground.sourceRoot}};
     const slot={release:"releaseSourceCut",ordinary:"ordinarySourceCut",playground:"sourceCut",forged:"releaseSourceCut"} as const;
     for(const row of fixture.cases){
      const request:Record<string,unknown>={producer:row.producer};for(const name of row.authorities)request[slot[name as keyof typeof slot]]=tokens[name];
      const oracle=db.query<{outcome:string},[number,number,number]>("select case when ?1>1 then 'One source-cut authority required' when ?1=0 and ?2=1 and ?3=1 then 'caching.compiler.original-source-cut-required' else 'none' end outcome").get(row.authorities.length,Number(row.invocation),Number(row.required))!.outcome;
      const run=()=>requireHeldSourceCutV1(request as never,row.invocation?invocation:undefined,child,row.required);
      if(row.expected==="none"||heldBy[row.expected]){expect(await run(),row.name).toEqual(row.expected==="none"?undefined:heldBy[row.expected]);if(row.expected==="none")expect(oracle,row.name).toBe("none");}
      else{await expect(run(),row.name).rejects.toThrow(row.expected);if(oracle!=="none")expect(oracle,row.name).toBe(row.expected);}
     }
     const sibling=routing.createIssuedResourceControlV1(invocation,"other",0);
     expect(()=>requireFrozenReleaseSourceLaneV1(invocation,release,sibling)).toThrow();
     expect(requireFrozenReleaseSourceLaneV1(invocation,release,child)).toEqual({sourceRoot:snapshot.root,sourceDigest:snapshot.digest});
    });
   });
   expect(()=>requireFrozenReleaseSourceLaneV1(invocation,expired,control)).toThrow("Live frozen release source custody required");
   await expect(withFrozenReleaseSourceLaneV1(root,{root:snapshot.root,digest:"0".repeat(64)},invocation,control,async()=>{})).rejects.toThrow("Exact frozen release checkout receipt required");
   await expect(withFrozenReleaseSourceLaneV1(root,{root,digest:snapshot.digest},invocation,control,async()=>{})).rejects.toThrow("Exact frozen release source and caller required");
  });
 }finally{db.close();mock.restore();if(old===undefined)delete process.env.SEMIO_LAND_CACHE;else process.env.SEMIO_LAND_CACHE=old;rmSync(box,{recursive:true,force:true});}
},30000);
