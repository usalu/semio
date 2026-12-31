import { expect,test } from "bun:test";
import { createHash } from "node:crypto";
import { chmod,lstat,mkdir,mkdtemp,readFile,readlink,rm,symlink,writeFile } from "node:fs/promises";
import { join } from "node:path";
import { retireCheckoutSnapshotV1,withCheckoutSnapshotV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts";
import { bimBuildSourceVerifierV1,deriveBimFirstPartyLinksV1,extractBimPlannedBindingsV1,verifyBimCandidateProjectionV1,withBimRuntimeBindingChecksV1,withBimPrivateWorkspaceV1 } from "./bim-private-workspace.ts";

test("the sealed source is reattested in a distinct writable workspace",async()=>{
  const generated=join(import.meta.dirname,"🗑️generated");
  await mkdir(generated,{recursive:true});
  const origin=await mkdtemp(join(generated,"owned-"));
  await mkdir(join(origin,"a"));
  await writeFile(join(origin,"a","source"),"model");
  const sourceHash=createHash("sha256").update("model").digest("hex");
  const link=process.platform!=="win32";
  if(link)await symlink("source",join(origin,"a","view"));
  const expected=createHash("sha256").update("f\ta/source\t"+sourceHash+"\t"+((await lstat(join(origin,"a","source"))).mode&0o111?"x":"-")+"\n"+(link?"l\ta/view\tsource\n":"")).digest("hex");
  const signal=new AbortController().signal;
  let privateRoot:string|undefined, reattested:string|undefined, sourceId:string|undefined;
  const previousCache=process.env.SEMIO_LAND_CACHE;
  process.env.SEMIO_LAND_CACHE=join(origin,"cache");
  try {
    await withCheckoutSnapshotV1({workspace:origin,entries:["a"],settle:false,omitGeneratedOutputs:true,expectedDigest:expected,signal},async assembled=>{
      sourceId=assembled.id;
      const request={origin,root:assembled.root,digest:assembled.digest,signal};
      await expect(withBimPrivateWorkspaceV1({...request,digest:"0".repeat(64)},async()=>{throw Error("unverified callback");})).rejects.toThrow("candidate digest");
      await withBimPrivateWorkspaceV1(request,async owned=>{
        privateRoot=owned.workspace;
        reattested=owned.source.root;
        expect(owned.source.digest).toBe(expected);
        expect(owned.source.origin).toBe(owned.workspace);
        expect(owned.state).toBe(join(owned.workspace,".cache"));
        expect(owned.workspace).not.toBe(assembled.root);
        expect(owned.source.root).not.toBe(owned.workspace);
        await expect(bimBuildSourceVerifierV1(owned,["a/source"])).rejects.toThrow("overlaps an authenticated source");
        const verify=await bimBuildSourceVerifierV1(owned,["a/build-receipt"]);
        const lane={liveRoot:owned.workspace,snapshotRoot:owned.source.root,mode:"root" as const,consistent:true};
        await verify(lane,"before");
        await expect(verify({...lane,liveRoot:origin},"before")).rejects.toThrow("exact private source lane");
        const generatedReceipt=join(owned.source.root,"a","build-receipt");
        await writeFile(generatedReceipt,"artifact");
        try {
          await expect(verify(lane,"before")).rejects.toThrow("differs from the authenticated candidate");
          await verify(lane,"after");
        } finally {await rm(generatedReceipt);}

        expect(await readFile(join(owned.workspace,"a","source"),"utf8")).toBe("model");
        if(link)expect(await readlink(join(owned.workspace,"a","view"))).toBe("source");
        await expect(readFile(join(owned.workspace,".snapshot.rows"))).rejects.toHaveProperty("code","ENOENT");
        await writeFile(join(owned.workspace,"a","build-receipt"),"artifact");
        await expect(readFile(join(owned.source.root,"a","build-receipt"))).rejects.toHaveProperty("code","ENOENT");
        await expect(readFile(join(assembled.root,"a","build-receipt"))).rejects.toHaveProperty("code","ENOENT");
      });
      await expect(lstat(privateRoot!)).rejects.toHaveProperty("code","ENOENT");
      await expect(lstat(reattested!)).rejects.toHaveProperty("code","ENOENT");
      let failedWorkspace:string|undefined;
      await expect(withBimPrivateWorkspaceV1(request,async owned=>{
        failedWorkspace=owned.workspace;
        throw Error("simulated build failure");
      })).rejects.toThrow("simulated build failure");
      await expect(lstat(failedWorkspace!)).rejects.toHaveProperty("code","ENOENT");
      await expect(withBimPrivateWorkspaceV1(request,async owned=>{
        const path=join(owned.source.root,"a","source");
        await chmod(path,0o644);
        await writeFile(path,"drift");
        return "quarantined";
      })).rejects.toThrow("private BIM source changed");
      expect(await readFile(join(assembled.root,"a","source"),"utf8")).toBe("model");
      let retainedOutput:string|undefined;
      await withBimPrivateWorkspaceV1(request,async owned=>{
        retainedOutput=join(owned.workspace,"a","product");
        await writeFile(retainedOutput,"quarantine");
      },{commit:async()=>{},rollback:async()=>{}});
      expect(await readFile(retainedOutput!,"utf8")).toBe("quarantine");
      let failedCommitRoot:string|undefined,rolledBack=false;const proof=join(origin,"public-proof.json");
      await expect(withBimPrivateWorkspaceV1(request,async owned=>{failedCommitRoot=owned.workspace;return "proof";},{commit:async()=>{await writeFile(proof,"partial publication");throw Error("publication failed");},rollback:async()=>{await rm(proof,{force:true});rolledBack=true;}})).rejects.toThrow("publication failed");
      expect(rolledBack).toBe(true);await expect(lstat(proof)).rejects.toHaveProperty("code","ENOENT");await expect(lstat(failedCommitRoot!)).rejects.toHaveProperty("code","ENOENT");
      let published=false,failedVerifyRoot:string|undefined;
      await expect(withBimPrivateWorkspaceV1(request,async owned=>{failedVerifyRoot=owned.workspace;await chmod(join(owned.source.root,"a","source"),0o644);await writeFile(join(owned.source.root,"a","source"),"changed");return "proof";},{commit:async()=>{published=true;},rollback:async()=>{published=false;}})).rejects.toThrow("private BIM source changed");
      expect(published).toBe(false);await expect(lstat(failedVerifyRoot!)).rejects.toHaveProperty("code","ENOENT");
      let failedBodyRoot:string|undefined;
      await expect(withBimPrivateWorkspaceV1(request,async owned=>{failedBodyRoot=owned.workspace;throw Error("build failed");},{commit:async()=>{published=true;},rollback:async()=>{published=false;}})).rejects.toThrow("build failed");
      expect(published).toBe(false);await expect(lstat(failedBodyRoot!)).rejects.toHaveProperty("code","ENOENT");
      let cancelledRoot:string|undefined;const abort=new AbortController();
      await expect(withBimPrivateWorkspaceV1({...request,signal:abort.signal},async owned=>{cancelledRoot=owned.workspace;return "proof";},{commit:async()=>{published=true;abort.abort();},rollback:async()=>{published=false;}})).rejects.toThrow();
      expect(published).toBe(false);await expect(lstat(cancelledRoot!)).rejects.toHaveProperty("code","ENOENT");

    });
  } finally {
    try {
      if(sourceId)await retireCheckoutSnapshotV1({workspace:origin,id:sourceId});
    } finally {
      if(previousCache===undefined)delete process.env.SEMIO_LAND_CACHE;else process.env.SEMIO_LAND_CACHE=previousCache;
      await rm(origin,{recursive:true,force:true});
    }
  }
},30000);

test("candidate projection checks exact source, links, projected entries and scope",async()=>{
 const origin=await mkdtemp(join(import.meta.dirname,"🗑️generated","bp-"));const state=join(origin,"state"),workspace=join(origin,"w");await mkdir(workspace);await writeFile(join(workspace,"source.ts"),"candidate");await symlink("/unavailable",join(workspace,"node_modules"));
 try{await withCheckoutSnapshotV1({workspace,state,entries:["source.ts","node_modules"],settle:false,omitGeneratedOutputs:true,environment:{...process.env,SEMIO_LAND_CACHE:origin}},async snapshot=>{
  const root=snapshot.root;await rm(join(root,"node_modules"));await mkdir(join(root,"node_modules"));await symlink("/authorized/provider",join(root,"node_modules","library"));
  const projection=[{kind:"directory",path:"node_modules"},{kind:"link",path:"node_modules/library",target:"/authorized/provider"}] as const;
  await verifyBimCandidateProjectionV1(root,snapshot.digest,projection);
  await expect(verifyBimCandidateProjectionV1(root,"0".repeat(64),projection)).rejects.toThrow();
  await expect(verifyBimCandidateProjectionV1(root,snapshot.digest,[...projection,{kind:"link",path:"source.ts",target:"/live"}])).rejects.toThrow();
  await expect(verifyBimCandidateProjectionV1(root,snapshot.digest,projection.slice(0,1))).rejects.toThrow();
  await rm(join(root,"node_modules","library"));await symlink("/live/provider",join(root,"node_modules","library"));
  await expect(verifyBimCandidateProjectionV1(root,snapshot.digest,projection)).rejects.toThrow();
  await rm(join(root,"node_modules","library"));
  await expect(verifyBimCandidateProjectionV1(root,snapshot.digest,projection)).rejects.toThrow();
 });}finally{await rm(origin,{recursive:true,force:true});}
},30000);

test("runtime contract checks planned ownership, first-party targets and provider lifetime",async()=>{
 const origin=await mkdtemp(join(import.meta.dirname,"🗑️generated","ba-")),workspace=join(origin,"w"),provider=join(origin,"provider");
 await mkdir(workspace);await writeFile(join(workspace,"source.ts"),"candidate");await symlink("/unavailable",join(workspace,"node_modules"));await mkdir(join(provider,"node_modules","library"),{recursive:true});
 try{await withCheckoutSnapshotV1({workspace,state:join(origin,"state"),entries:["source.ts","node_modules"],settle:false,omitGeneratedOutputs:true,environment:{...process.env,SEMIO_LAND_CACHE:origin}},async snapshot=>{
  const root=snapshot.root;await rm(join(root,"node_modules"));await mkdir(join(root,"node_modules"));
  await symlink(join(root,"source.ts"),join(root,"node_modules","first"));await symlink(join(provider,"node_modules","library"),join(root,"node_modules","library"));
  const projection=[{kind:"directory",path:"node_modules"},{kind:"link",path:"node_modules/first",target:join(root,"source.ts")},{kind:"link",path:"node_modules/library",target:join(provider,"node_modules","library")}] as const;
  const request={workspace,root,digest:snapshot.digest,projection,firstParty:new Map([["node_modules/first","source.ts"]])},generation="a".repeat(64),signal=new AbortController().signal;let active=false,checks=0,inventoryDigest="b".repeat(64);
  const issued={workspace,signal,bindings:new Map([[join(workspace,"node_modules"),join(provider,"node_modules")]]),planned:new Map([[join(workspace,"node_modules"),generation]]),generations:new Map([[provider,{generation,verify:async()=>{expect(active).toBe(true);checks++;return {sha256:inventoryDigest};}}]])};
  const scope=async(body:any)=>{active=true;try{return await body(issued);}finally{active=false;}};
  expect(await withBimRuntimeBindingChecksV1(request,scope,async()=>{expect(active).toBe(true);return "ok";})).toBe("ok");expect(checks).toBe(2);expect(active).toBe(false);
  await expect(withBimRuntimeBindingChecksV1({...request,firstParty:new Map([["node_modules/first","other.ts"]])},scope,async()=>{})).rejects.toThrow();
  issued.planned.set(join(workspace,"node_modules"),"c".repeat(64));await expect(withBimRuntimeBindingChecksV1(request,scope,async()=>{})).rejects.toThrow("planned generation");issued.planned.set(join(workspace,"node_modules"),generation);
  await expect(withBimRuntimeBindingChecksV1(request,scope,async()=>{issued.planned.set(join(workspace,"node_modules"),"d".repeat(64));})).rejects.toThrow("binding changed");issued.planned.set(join(workspace,"node_modules"),generation);
  await expect(withBimRuntimeBindingChecksV1(request,scope,async()=>{inventoryDigest="e".repeat(64);})).rejects.toThrow("inventory changed");inventoryDigest="b".repeat(64);
  issued.workspace=origin;await expect(withBimRuntimeBindingChecksV1(request,scope,async()=>{})).rejects.toThrow("owner differs");issued.workspace=workspace;
  await rm(join(root,"node_modules","library"));await symlink(join(workspace,"source.ts"),join(root,"node_modules","library"));await expect(withBimRuntimeBindingChecksV1({...request,projection:[...projection.slice(0,2),{kind:"link",path:"node_modules/library",target:join(workspace,"source.ts")}]},scope,async()=>{})).rejects.toThrow("escapes its issued provider");
 });}finally{await rm(origin,{recursive:true,force:true});}
},30000);

test("correlates native planned scope rows to exact issued source and provider generations",()=>{
 const workspace=join(import.meta.dirname,"candidate"),provider=join(import.meta.dirname,"provider"),source=join(workspace,"node_modules"),target=join(provider,"node_modules"),generation="a".repeat(64);
 const row={scope:".",generation,receiptFingerprint:"receipt-fingerprint",bindings:[{sourceDirectory:source,targetDirectory:target}]};
 const report={version:1 as const,sha256:"b".repeat(64),scopes:[row]},captured=new Map([[source,target]]),providers=new Map([[provider,{generation}]]);
 expect(extractBimPlannedBindingsV1(workspace,report,captured,providers).get(source)).toBe(generation);
 for(const invalid of [{...row,generation:null},{...row,receiptFingerprint:null},{...row,bindings:[]},{...row,bindings:[row.bindings[0]!,row.bindings[0]!]},{...row,bindings:[{sourceDirectory:join(import.meta.dirname,"outside","node_modules"),targetDirectory:target}]}])expect(()=>extractBimPlannedBindingsV1(workspace,{...report,scopes:[invalid]},captured,providers)).toThrow();
 expect(()=>extractBimPlannedBindingsV1(workspace,report,new Map([[source,join(provider,"other")]]),providers)).toThrow();
 expect(()=>extractBimPlannedBindingsV1(workspace,report,captured,new Map([[provider,{generation:"c".repeat(64)}]]))).toThrow();
 expect(()=>extractBimPlannedBindingsV1(workspace,report,new Map([...captured,[join(workspace,"other","node_modules"),target]]),providers)).toThrow();
 expect(()=>extractBimPlannedBindingsV1(workspace,{...report,scopes:[row,row]},captured,providers)).toThrow();
});

import {withCurrentBunWorkspaceOwnershipV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🗂️workspaces/🟦️bun/🟦️.ts";

test("native ownership custody derives first-party names and refuses changed manifests",async()=>{
 const root=await mkdtemp(join(import.meta.dirname,"🗑️generated","bo-"));
 try{await mkdir(join(root,"members/a"),{recursive:true});await writeFile(join(root,"package.json"),JSON.stringify({name:"owner",private:true,workspaces:["members/a"],semio:{workspace:{schemaVersion:1,members:["members/**"],owners:[]}}}));await writeFile(join(root,"members/a/package.json"),JSON.stringify({name:"@example/widget",version:"1.0.0"}));
  const projection=[{kind:"link",path:"node_modules/@example/widget",target:"unused"},{kind:"link",path:"node_modules/thirdparty",target:"unused"}] as const;
  await expect(withCurrentBunWorkspaceOwnershipV1(root,{kind:"all"},{signal:new AbortController().signal,advance:async()=>{}},async custody=>{
   const links=await deriveBimFirstPartyLinksV1(root,custody,projection);expect([...links]).toEqual([["node_modules/@example/widget","members/a"]]);
   await writeFile(join(root,"members/a/package.json"),JSON.stringify({name:"@example/changed",version:"1.0.0"}));await expect(deriveBimFirstPartyLinksV1(root,custody,projection)).rejects.toThrow();
  })).rejects.toThrow();
 }finally{await rm(root,{recursive:true,force:true});}
},30000);

test("language-neutral planned binding vectors agree with extraction",async()=>{
 const rows=JSON.parse(await readFile(join(import.meta.dirname,"bim-runtime-binding.vectors.json"),"utf8"));const workspace=join(import.meta.dirname,"candidate"),provider=join(import.meta.dirname,"provider"),source=join(workspace,"node_modules"),target=join(provider,"node_modules");
 for(const row of rows){const planned=row.planned.repeat(64),generation=row.captured.repeat(64),report={version:1 as const,sha256:"b".repeat(64),scopes:[{scope:".",generation:planned,receiptFingerprint:row.ready?"receipt":null,bindings:[{sourceDirectory:source,targetDirectory:target}]}]};let accepted=true;try{extractBimPlannedBindingsV1(workspace,report,new Map([[source,target]]),new Map([[provider,{generation}]]));}catch{accepted=false;}expect(accepted,row.name).toBe(row.accepted);}
});
