import { expect,test } from "bun:test";
import { chmodSync,existsSync,mkdirSync,mkdtempSync,readFileSync,rmSync,statSync,writeFileSync } from "node:fs";
import { dirname,join } from "node:path";
import { Database } from "bun:sqlite";
import { landChangesetV1,landCheckoutV1,landClosureIdentityV1,readLandPolicyV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🟦️.ts";
import { STAGE_RUN_PROTOCOL_V1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🎭️stage-run/🟦️.ts";
import { withCheckoutSnapshotV1,withVerifiedCheckoutSnapshotV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts";
import { closeBimSourceLayerV1,prepareBimSourceLayerV1,withBimCandidateLayerV1,withBimReviewedSourceLayerV1 } from "./bim-candidate-layer.ts";
import fixture from "./bim-candidate-layer.vectors.json";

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
    const policy=readLandPolicyV1();
    await withCheckoutSnapshotV1({workspace,entries:["✏️s"],readOnly:true,settle:false,signal},async parent=>{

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
