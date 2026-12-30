import {test,expect} from "bun:test";
import {mkdtemp,mkdir,writeFile,symlink,rm,lstat} from "node:fs/promises";
import {join,dirname} from "node:path";
import {createHash} from "node:crypto";
import {snapshotPhysicalHashV1,verifyCoreSteadyLandingV1} from "./steady-consumer";
import {withCheckoutSnapshotV1,withVerifiedCheckoutSnapshotV1,readCheckoutSnapshotRowsV1,checkoutSnapshotBaseV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts";
test("snapshot rows require physical files and ledger agreement",async()=>{
 const root=await mkdtemp(join(import.meta.dirname,"🗑️generated","steady-fixture-"));
 try{
  await mkdir(join(root,"src"));await writeFile(join(root,"src","x"),"one");
  const hash=createHash("sha256").update("one").digest("hex"),ledger=new Map([["src/x",hash]]);
  expect(await snapshotPhysicalHashV1(root,"src/x",ledger)).toBe(hash);
  expect(await snapshotPhysicalHashV1(root,"src/missing",ledger)).toBeNull();
  await expect(snapshotPhysicalHashV1(root,"src/x",new Map())).rejects.toThrow();
  await expect(snapshotPhysicalHashV1(root,"src/missing",new Map([["src/missing",hash]]))).rejects.toThrow();
  await expect(snapshotPhysicalHashV1(root,"../x",ledger)).rejects.toThrow();
  if(process.platform!=="win32"){await symlink("src",join(root,"alias"));await expect(snapshotPhysicalHashV1(root,"alias/x",new Map([["alias/x",hash]]))).rejects.toThrow()}
 }finally{await rm(root,{recursive:true,force:true})}
});
test("real adapter refuses missing producer record",async()=>{
 const workspace=join(import.meta.dirname,"../../../../../../..");
 await expect(verifyCoreSteadyLandingV1({workspace,producerRun:"20000101T000000000Z-1-aaaaaa",o1Run:"20000101T000000001Z-2-bbbbbb",descriptorDigest:"a".repeat(64),signal:new AbortController().signal})).rejects.toThrow();
});

test("managed checkout verifies a physical retained row",async()=>{
 const root=await mkdtemp(join(import.meta.dirname,"🗑️generated","steady-managed-")),old=process.env.SEMIO_LAND_CACHE;process.env.SEMIO_LAND_CACHE=join(import.meta.dirname,"🗑️generated");const own=dirname(checkoutSnapshotBaseV1(root));expect(await lstat(own).then(()=>true,(e:any)=>{if(e.code==="ENOENT")return false;throw e})).toBe(false);
 try{await mkdir(join(root,"src"));await writeFile(join(root,"src","x"),"one");const signal=new AbortController().signal;await withCheckoutSnapshotV1({workspace:root,entries:["src"],settle:false,readOnly:true,signal},async snapshot=>withVerifiedCheckoutSnapshotV1({workspace:root,digest:snapshot.digest,signal},async held=>{const ledger=await readCheckoutSnapshotRowsV1(held.root);await held.requireFiles(["src/x"]);expect(await snapshotPhysicalHashV1(held.root,"src/x",ledger)).toBe(createHash("sha256").update("one").digest("hex"));expect(await snapshotPhysicalHashV1(held.root,"src/missing",ledger)).toBeNull()}));}finally{await rm(own,{recursive:true,force:true});if(old===undefined)delete process.env.SEMIO_LAND_CACHE;else process.env.SEMIO_LAND_CACHE=old;await rm(root,{recursive:true,force:true})}
});
