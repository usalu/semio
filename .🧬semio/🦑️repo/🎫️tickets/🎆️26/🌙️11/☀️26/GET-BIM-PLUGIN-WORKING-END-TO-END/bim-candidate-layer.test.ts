import { expect,test } from "bun:test";
import { chmodSync,existsSync,mkdirSync,mkdtempSync,readFileSync,readlinkSync,renameSync,rmSync,statSync,symlinkSync,writeFileSync } from "node:fs";
import { dirname,join } from "node:path";
import { Database } from "bun:sqlite";
import { landChangesetV1,landCheckoutV1,landClosureIdentityV1,readLandPolicyV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🟦️.ts";
import { STAGE_RUN_PROTOCOL_V1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🎭️stage-run/🟦️.ts";
import { withCheckoutSnapshotV1,withVerifiedCheckoutSnapshotV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts";
import { closeBimSourceLayerV1,prepareBimSourceLayerV1,withBimCandidateLayerV1,withBimReviewedSourceLayerV1 } from "./bim-candidate-layer.ts";
import fixture from "./bim-candidate-layer.vectors.json";
import cargoFixture from "./bim-candidate-cargo-layer.vectors.json";

const put=(root:string,path:string,bytes:string)=>{
  const file=join(root,path);mkdirSync(dirname(file),{recursive:true});writeFileSync(file,bytes);
};

test("a separately closed Rust and host overlay produces an exact release source without new Cargo locks",async()=>{
  const base=mkdtempSync(join(import.meta.dirname,"🗑️generated","bl-")),workspace=join(base,"parent");
  const locks=join(base,"layer"),signal=new AbortController().signal;
  const previousCache=process.env.SEMIO_LAND_CACHE;
  process.env.SEMIO_LAND_CACHE=join(base,"cache");
  try {
    for(const [path,value]of Object.entries(fixture.roots))put(workspace,path,value);
    const dependency=join(base,"missing-provider","node_modules");
    symlinkSync(dependency,join(workspace,"node_modules"),"dir");
    const policy=readLandPolicyV1();
    await withCheckoutSnapshotV1({workspace,entries:["✏️s","node_modules"],readOnly:true,settle:false,signal},async parent=>{

      const reviewRoot=join(base,"reviewed"),objects=join(base,"objects"),reviewRootFiles=[fixture.first,fixture.second];
      const plan={schema:"semio.bim.source-layer-review/v1",changes:reviewRootFiles.flatMap((rows,index)=>Object.entries(rows).map(([path,bytes])=>{
        const after=Bun.SHA256.hash(bytes,"hex"),source=index===0?"object":"live";
        if(source==="object")put(objects,after,bytes);else put(reviewRoot,path,bytes);
        return {stage:index===0?"guest":"host",path,before:Bun.SHA256.hash(readFileSync(join(parent.root,path)),"hex"),after,source};
      }))};
      const ready=join(base,"prepared"),prior={origin:parent.origin,root:parent.root,digest:parent.digest};
      const stages=await prepareBimSourceLayerV1(prior,reviewRoot,ready,plan,signal,objects);
      expect(stages).toEqual([join(ready,"guest"),join(ready,"host")]);
      const rows=stages.map(path=>landChangesetV1(path,policy)),closure=landClosureIdentityV1(rows);
      expect(rows.map(row=>row.stage.closure)).toEqual([closure,closure]);
      await expect(prepareBimSourceLayerV1(prior,reviewRoot,join(base,"stale"),{
        ...plan,changes:plan.changes.map(row=>row.source==="live"?{...row,after:"0".repeat(64)}:row),
      },signal,objects)).rejects.toThrow("postimage");
      expect(existsSync(join(base,"stale"))).toBe(false);
      const options={parent:prior,stages,locks,signal,environment:{...process.env,SEMIO_LANGUAGE:"en"}};
      let cargo=0;
      const ports={policy,journal:null,overlayBase:join(base,"overlay"),rule:{...STAGE_RUN_PROTOCOL_V1,maximumOverlayCharacters:512},
        cargo:async()=>{cargo++;throw Error("A Cargo-neutral layer invoked the resolver");}};
      const closed=await closeBimSourceLayerV1(options,ports);
      expect(cargo).toBe(0);
      expect(closed.closure).toBe(closure);
      expect(landChangesetV1(locks,policy).entries).toHaveLength(0);
      const sealed=await withBimCandidateLayerV1(options,closed,ports,async candidate=>{
        expect(candidate.digest).not.toBe(parent.digest);
        expect(readlinkSync(join(candidate.root,"node_modules"))).toBe(dependency);
        expect(existsSync(join(candidate.root,"node_modules"))).toBe(false);
        using sqlite=new Database(":memory:");
        sqlite.run("create table staged (path text primary key, bytes text)");
        const insert=sqlite.query("insert or replace into staged values (?1,?2)");
        for(const set of [fixture.roots,fixture.first,fixture.second])for(const [path,value]of Object.entries(set))insert.run(path,value);
        const expected=Object.fromEntries((sqlite.query("select * from staged").all() as {path:string;bytes:string}[]).map(row=>[row.path,row.bytes]));
        expect(expected).toEqual(fixture.expected);
        for(const [path,bytes]of Object.entries(expected))expect(readFileSync(join(candidate.root,path),"utf8")).toBe(bytes);
        for(const [path,bytes]of Object.entries(fixture.roots))expect(readFileSync(join(parent.root,path),"utf8")).toBe(bytes);
        return {origin:candidate.origin,root:candidate.root,digest:candidate.digest};
      });
      await withVerifiedCheckoutSnapshotV1({workspace:sealed.origin,digest:sealed.digest,signal,immutableFiles:true},async held=>{
        expect(held.root).toBe(sealed.root);
        expect(readFileSync(join(held.root,"✏️s/ws/member/src/lib.rs"),"utf8")).toBe(fixture.expected["✏️s/ws/member/src/lib.rs"]);
      });

      const single=join(base,"single");mkdirSync(single);
      await withBimReviewedSourceLayerV1({parent:prior,live:reviewRoot,work:single,review:plan,signal,environment:options.environment,objects},ports,async (candidate,proof)=>{
        expect(candidate.digest).toBe(sealed.digest);
        expect(proof.parentDigest).toBe(parent.digest);
        expect(proof.closure).toBe(closed.closure);
      });
      expect(cargo).toBe(0);
      const invalid={...closed,receipt:"0".repeat(64)};
      await expect(withBimCandidateLayerV1(options,invalid,ports,async()=>{})).rejects.toThrow();
      const dependencyStage=join(base,"deps"),manifest="✏️s/ws/member/Cargo.toml";
      landCheckoutV1(parent.root,dependencyStage,[manifest],{lane:"agent",title:"dependency fixture"},parent.root,policy);
      put(dependencyStage,"tree/"+manifest,"[package]\nname = \"changed-sheet\"\nversion = \"0.1.0\"\n");
      await expect(closeBimSourceLayerV1({...options,stages:[dependencyStage,stages[1]!],locks:join(base,"denied")},ports))
        .rejects.toThrow("dependency input");
      expect(cargo).toBe(0);

      const tampered=join(base,"tampered"),parentFile=join(parent.root,"✏️s/ws/member/src/lib.rs");
      const original=readFileSync(parentFile),mode=statSync(parentFile).mode & 0o777;
      mkdirSync(tampered);
      let captured=false;
      try {
        await expect(withBimReviewedSourceLayerV1({
          parent:prior,live:reviewRoot,work:tampered,review:plan,signal,environment:options.environment,objects,
        },ports,async candidate=>{
          expect(candidate.digest).toBe(sealed.digest);
          captured=true;
          chmodSync(parentFile,mode | 0o200);
          writeFileSync(parentFile,Buffer.alloc(original.length,88));
          chmodSync(parentFile,mode);
        })).rejects.toThrow("build.exact-checkout-generation-receipt-required");
        expect(captured).toBe(true);
      } finally {
        chmodSync(parentFile,mode | 0o200);
        writeFileSync(parentFile,original);
        chmodSync(parentFile,mode);
      }
    });
  } finally {
    if(previousCache===undefined)delete process.env.SEMIO_LAND_CACHE;
    else process.env.SEMIO_LAND_CACHE=previousCache;
    rmSync(base,{recursive:true,force:true});
  }
},20000);

test("an explicitly reviewed Cargo layer seals the native lock group under the same parent",async()=>{
  const base=mkdtempSync(join(import.meta.dirname,"🗑️generated","cd-")),workspace=join(base,"parent");
  const signal=new AbortController().signal;
  const previousCache=process.env.SEMIO_LAND_CACHE;
  process.env.SEMIO_LAND_CACHE=join(base,"cache");
  try {
    for(const [path,value]of Object.entries(fixture.roots))put(workspace,path,value);
    const policy=readLandPolicyV1(), work=join(base,"layer"),objects=join(base,"objects");
    const lockPath="✏️s/ws/Cargo.lock", manifest="✏️s/ws/member/Cargo.toml";
    mkdirSync(work);
    await withCheckoutSnapshotV1({workspace,entries:["✏️s"],readOnly:true,settle:false,signal},async parent=>{
      const sha=(bytes:Uint8Array|string)=>Bun.SHA256.hash(bytes,"hex");
      const changes=Object.entries(cargoFixture.changed).map(([path,bytes])=>{
        const after=sha(bytes);put(objects,after,bytes);
        return {stage:"guest",path,before:sha(readFileSync(join(parent.root,path))),after,source:"object"};
      });
      const review={schema:"semio.bim.source-layer-review/v1",dependencyMode:"cargo",changes};
      const environment={...process.env,SEMIO_LANGUAGE:"en"};
      const request={parent,live:workspace,work,review,signal,environment,objects};
      let calls=0;
      const ports={policy,journal:null,overlayBase:join(base,"overlay"),rule:{...STAGE_RUN_PROTOCOL_V1,maximumOverlayCharacters:512},
        cargo:async request=>{
          calls++;
          const argumentsText=request.arguments.join(" ");
          expect(argumentsText).toContain("update --workspace");
          expect(readFileSync(join(request.overlay,manifest),"utf8")).toBe(cargoFixture.changed[manifest]);
          put(request.overlay,lockPath,cargoFixture.lock);
          return {status:0,output:""};
        },
      };
      const lockRow={stage:"guest",path:lockPath,before:sha(readFileSync(join(parent.root,lockPath))),after:sha(cargoFixture.lock),source:"object"};
      const bad={...review,changes:[...changes,lockRow]};
      await expect(prepareBimSourceLayerV1(parent,workspace,join(base,"denied"),bad,signal,objects)).rejects.toThrow("source");
      await withBimReviewedSourceLayerV1(request,ports,async(candidate,closed)=>{
        expect(closed.parentDigest).toBe(parent.digest);
        expect(closed.receipt).toMatch(/^[a-f0-9]{64}$/u);
        expect(calls).toBe(1);
        using sqlite=new Database(":memory:");
        sqlite.run("create table staged (path text primary key, bytes text)");
        const insert=sqlite.query("insert or replace into staged values (?,?)");
        for(const [path,bytes] of Object.entries({...fixture.roots,...cargoFixture.changed,[lockPath]:cargoFixture.lock}))insert.run(path,bytes);
        for(const row of sqlite.query("select * from staged").all() as {path:string;bytes:string}[])expect(readFileSync(join(candidate.root,row.path),"utf8")).toBe(row.bytes);
        expect(readFileSync(join(parent.root,lockPath),"utf8")).toBe(fixture.roots[lockPath]);
      });
    });
  } finally {
    if(previousCache===undefined)delete process.env.SEMIO_LAND_CACHE;
    else process.env.SEMIO_LAND_CACHE=previousCache;
    rmSync(base,{recursive:true,force:true});
  }
},20000);

test("Cargo layers capture all native lock slices and reject omissions and tampering",async()=>{
 const vectors=JSON.parse(readFileSync(join(import.meta.dirname,"bim-candidate-slices.vectors.json"),"utf8"));
 const base=mkdtempSync(join(import.meta.dirname,"🗑️generated","cs-")),workspace=join(base,"parent"),objects=join(base,"objects"),signal=new AbortController().signal;
 const old=process.env.SEMIO_LAND_CACHE,oldCeiling=process.env.GIT_CEILING_DIRECTORIES;
 process.env.SEMIO_LAND_CACHE=join(base,"cache");
 const manifest=(name:string)=>"[package]\nname = \""+name+"\"\nversion = \"0.1.0\"\nedition = \"2021\"\n";
 const lock=(name:string)=>"# "+"x".repeat(vectors.padding)+"\nversion = 4\n\n[[package]]\nname = \""+name+"\"\nversion = \"0.1.0\"\n";
 const sha=(bytes:Uint8Array|string)=>Bun.SHA256.hash(bytes,"hex");
 try {
  for(const row of vectors.workspaces){put(workspace,row.directory+"/Cargo.toml",manifest(row.before));put(workspace,row.directory+"/Cargo.lock",lock(row.before));put(workspace,row.directory+"/src/lib.rs","pub fn layer() -> u8 { 1 }\n");}
  const policy=readLandPolicyV1(),small={...policy,limits:{...policy.limits,maximumBytes:512}};
  await withCheckoutSnapshotV1({workspace,entries:["✏️s"],readOnly:true,settle:false,signal},async parent=>{
   process.env.GIT_CEILING_DIRECTORIES=dirname(parent.root);
   const changes=vectors.workspaces.flatMap((row:any)=>[[row.directory+"/Cargo.toml",manifest(row.after)],[row.directory+"/src/lib.rs",vectors.source]].map(([path,bytes])=>{const after=sha(bytes);put(objects,after,bytes);return {stage:"guest",path,before:sha(readFileSync(join(parent.root,path))),after,source:"object"};}));
   const review={schema:"semio.bim.source-layer-review/v1",dependencyMode:"cargo",changes};
   const stages=await prepareBimSourceLayerV1(parent,workspace,join(base,"sources"),review,signal,objects);
   const options={parent,stages,locks:join(base,"locks"),signal,environment:{...process.env,SEMIO_LANGUAGE:"en"},dependencyMode:"cargo" as const};
   const calls:string[]=[];
   const ports={policy:small,journal:null,overlayBase:join(base,"overlay"),rule:{...STAGE_RUN_PROTOCOL_V1,maximumOverlayCharacters:512},cargo:async(request:any)=>{
    const path=request.arguments[request.arguments.indexOf("--manifest-path")+1],row=vectors.workspaces.find((candidate:any)=>path===candidate.directory+"/Cargo.toml");
    expect(row).toBeDefined();calls.push(path);expect(readFileSync(join(request.overlay,path),"utf8")).toBe(manifest(row.after));
    put(request.overlay,row.directory+"/Cargo.lock",lock(row.after));return {status:0,output:""};
   }};
   const closed=await closeBimSourceLayerV1(options,ports),second=join(options.locks,"parts","1");
   const slices=[options.locks,second].map(path=>landChangesetV1(path,small));
   expect(calls.sort()).toEqual(vectors.workspaces.map((row:any)=>row.directory+"/Cargo.toml").sort());
   expect(slices.flatMap(slice=>slice.entries.map(entry=>entry.path)).sort()).toEqual(vectors.workspaces.map((row:any)=>row.directory+"/Cargo.lock").sort());
   expect(slices.every(slice=>slice.stage.lockGroup?.count===2)).toBe(true);
   await withBimCandidateLayerV1(options,closed,ports,async candidate=>{for(const row of vectors.workspaces){
    expect(readFileSync(join(candidate.root,row.directory,"Cargo.toml"),"utf8")).toBe(manifest(row.after));
    expect(readFileSync(join(candidate.root,row.directory,"Cargo.lock"),"utf8")).toBe(lock(row.after));
    expect(readFileSync(join(parent.root,row.directory,"Cargo.toml"),"utf8")).toBe(manifest(row.before));
    expect(readFileSync(join(parent.root,row.directory,"Cargo.lock"),"utf8")).toBe(lock(row.before));
   }});
   const stage=join(second,"stage.json"),saved=readFileSync(stage);
   renameSync(stage,stage+".held");try {await expect(withBimCandidateLayerV1(options,closed,ports,async()=>{})).rejects.toThrow();}finally {renameSync(stage+".held",stage);}
   try {const altered=JSON.parse(saved.toString());altered.title+=" altered";writeFileSync(stage,JSON.stringify(altered));await expect(withBimCandidateLayerV1(options,closed,ports,async()=>{})).rejects.toThrow();}finally {writeFileSync(stage,saved);}
  });
 } finally {
  if(old===undefined)delete process.env.SEMIO_LAND_CACHE;else process.env.SEMIO_LAND_CACHE=old;
  if(oldCeiling===undefined)delete process.env.GIT_CEILING_DIRECTORIES;else process.env.GIT_CEILING_DIRECTORIES=oldCeiling;
  rmSync(base,{recursive:true,force:true});
 }
},20000);
