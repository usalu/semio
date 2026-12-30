import { expect,test } from "bun:test";
import { createHash } from "node:crypto";
import { chmod,lstat,mkdir,mkdtemp,readFile,readlink,rm,symlink,writeFile } from "node:fs/promises";
import { join } from "node:path";
import { retireCheckoutSnapshotV1,withCheckoutSnapshotV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts";
import { bimBuildSourceVerifierV1,withBimPrivateWorkspaceV1 } from "./bim-private-workspace.ts";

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
        owned.retain();
        retainedOutput=join(owned.workspace,"a","product");
        await writeFile(retainedOutput,"quarantine");
      });
      expect(await readFile(retainedOutput!,"utf8")).toBe("quarantine");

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
