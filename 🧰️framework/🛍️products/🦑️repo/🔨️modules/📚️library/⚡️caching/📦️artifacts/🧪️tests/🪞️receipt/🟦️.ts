import {test,expect} from "bun:test";
import {mkdtempSync,mkdirSync,rmSync,symlinkSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import fixture from "./🔣️.json" with {type:"json"};
import {artifactReceiptPathV1,artifactReceiptLocationV1} from "../../🧾️receipt-path/🟦️.ts";
import {observeStoreContentV1,verifyStoreReceiptV1} from "../../../../🏗️build/🧾️store-receipt/🟨️.mjs";

test("publication receipt uses only a physically identical workspace cache alias",async()=>{
 const base=mkdtempSync(join(tmpdir(),"receipt-alias-")),workspace=join(base,"workspace"),machine=join(base,"machine"),other=join(base,"foreign"),prior=process.env.SEMIO_MACHINE_STATE_DIRECTORY;
 try{
  mkdirSync(workspace);mkdirSync(join(machine,"b","p"),{recursive:true});mkdirSync(other);writeFileSync(join(machine,fixture.physicalChild,"unit"),fixture.payload);
  mkdirSync(join(workspace,".cache/b/p"),{recursive:true});symlinkSync(machine,join(workspace,".cache/b/p/m"),process.platform==="win32"?"junction":"dir");delete process.env.SEMIO_MACHINE_STATE_DIRECTORY;
  const physical=join(machine,fixture.physicalChild),alias=join(workspace,fixture.receiptPath);
  expect(artifactReceiptPathV1(workspace,physical,"products")).toBe(alias);
  const entry=await observeStoreContentV1(workspace,artifactReceiptPathV1(workspace,physical,"products"));
  expect(entry.path).toBe(fixture.receiptPath);
  expect((await verifyStoreReceiptV1(workspace,{version:1,project:"test",target:"build",entries:[entry],links:[]})).state).toBe("valid");
  mkdirSync(join(workspace,".cache/b/r"),{recursive:true});symlinkSync(other,join(workspace,".cache/b/r/m"),process.platform==="win32"?"junction":"dir");
  mkdirSync(join(other,"cargo"));writeFileSync(join(other,"cargo","unit"),fixture.payload);
  expect(artifactReceiptPathV1(workspace,join(other,"cargo"),"rust")).toBe(join(workspace,".cache/b/r/m/cargo"));
  expect(artifactReceiptPathV1(workspace,join(other,"cargo"),"products")).toBe(join(other,"cargo"));
  expect(artifactReceiptPathV1(workspace,other,"products")).toBe(other);
  await expect(observeStoreContentV1(workspace,artifactReceiptPathV1(workspace,other,"products"))).rejects.toThrow();
  rmSync(join(workspace,".cache/b/p/m"));symlinkSync(other,join(workspace,".cache/b/p/m"),process.platform==="win32"?"junction":"dir");
  expect(artifactReceiptPathV1(workspace,physical,"products")).toBe(physical);
  await expect(observeStoreContentV1(workspace,artifactReceiptPathV1(workspace,physical,"products"))).rejects.toThrow();
 }finally{if(prior===undefined)delete process.env.SEMIO_MACHINE_STATE_DIRECTORY;else process.env.SEMIO_MACHINE_STATE_DIRECTORY=prior;rmSync(base,{recursive:true,force:true});}
});

test("snapshot publication receipt observes the issued original machine workspace",async()=>{
 const base=mkdtempSync(join(tmpdir(),"receipt-snapshot-")),live=join(base,"live"),snapshot=join(base,"snapshot"),physical=join(live,fixture.snapshotReceiptPath),caller={workspaceRoot:snapshot,originalRoot:live};
 try{mkdirSync(physical,{recursive:true});mkdirSync(snapshot);writeFileSync(join(physical,"unit"),fixture.payload);const {workspace:root,path}=artifactReceiptLocationV1(caller,snapshot,physical,"products"),entry=await observeStoreContentV1(root,path);expect(root).toBe(live);expect(entry.path).toBe(fixture.snapshotReceiptPath);expect(entry.sha256).toBe(fixture.snapshotTreeSha256);expect((await verifyStoreReceiptV1(live,{version:1,project:"test",target:"build",entries:[entry],links:[]})).state).toBe("valid");await expect(observeStoreContentV1(snapshot,physical)).rejects.toThrow();}finally{rmSync(base,{recursive:true,force:true});}
});
