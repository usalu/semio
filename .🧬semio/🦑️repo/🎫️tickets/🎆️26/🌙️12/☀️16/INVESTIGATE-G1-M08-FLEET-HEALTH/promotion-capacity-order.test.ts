import {expect, test} from "bun:test";
import {Database} from "bun:sqlite";
import {mkdtempSync, mkdirSync, rmSync} from "node:fs";
import {join} from "node:path";
import vectors from "./promotion-capacity-vectors.json";
import {resolveSealedImplementationV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏛️sealed/📤️promotion/🟦️.ts";
import {sealedEntryOfV1, sealedPolicyV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏛️sealed/🟦️.ts";
import {fixtureCaptureV1, fixtureEntryV1, fixtureLoaderV1, makeFixtureWorkspaceV1, testPolicyV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏛️sealed/🧪️tests/🧫️fixtures/🟦️.ts";

test("waiting for publication capacity does not hold the promotion lock",async()=>{
 const generated=join(import.meta.dir,"🗑️generated");
 mkdirSync(generated,{recursive:true});
 const root=mkdtempSync(join(generated,"capacity-order-")),entry=sealedEntryOfV1(root,"tool.ts"),stop=Error("capacity requested");
 mkdirSync(entry.directory,{recursive:true});
 let inspected=false;
 try{
  await expect(resolveSealedImplementationV1(root,entry,{
   current:true,environment:{},policy:{...sealedPolicyV1,lock:{...sealedPolicyV1.lock,busyTimeoutMilliseconds:0}},
   due:async()=>{
    const probe=new Database(entry.lock);
    try{probe.exec("PRAGMA busy_timeout=0");probe.exec("BEGIN EXCLUSIVE");inspected=true;probe.exec("ROLLBACK");}
    finally{probe.close();}
    throw stop;
   },
   capture:async()=>{throw Error("capacity was not requested");},write:()=>{}
  })).rejects.toBe(stop);
  expect(inspected).toBe(vectors.lockAvailableDuringCapacity);
 }finally{rmSync(root,{recursive:true,force:true});}
});


test("a peer that publishes while capacity is pending is adopted without a duplicate capture",async()=>{
 const generated=join(import.meta.dir,"🗑️generated");
 mkdirSync(generated,{recursive:true});
 const root=makeFixtureWorkspaceV1("A",generated),entry=sealedEntryOfV1(root,fixtureEntryV1);
 let peerStatus="",captures=0;
 try{
  const result=await resolveSealedImplementationV1(root,entry,{
   current:true,environment:{},policy:testPolicyV1,loader:fixtureLoaderV1,write:()=>{},
   due:async()=>{
    const probe=new Database(entry.lock);
    try{probe.exec("PRAGMA busy_timeout=0");probe.exec("BEGIN EXCLUSIVE");probe.exec("ROLLBACK");}
    finally{probe.close();}
    const peer=await resolveSealedImplementationV1(root,entry,{
     current:true,environment:{},policy:testPolicyV1,capture:fixtureCaptureV1(root),loader:fixtureLoaderV1,write:()=>{}
    });
    peerStatus=peer.status;
   },
   capture:async()=>{captures++;throw Error("duplicate capture");}
  });
  expect(peerStatus).toBe(vectors.peerPromotion);
  expect(result.status).toBe(vectors.servedAfterPeer);
  expect(captures).toBe(vectors.duplicateCaptures);
 }finally{rmSync(root,{recursive:true,force:true});}
});


test("cancelling a capacity wait leaves the promotion lock available",async()=>{
 const generated=join(import.meta.dir,"🗑️generated");
 mkdirSync(generated,{recursive:true});
 const root=mkdtempSync(join(generated,"capacity-cancel-")),entry=sealedEntryOfV1(root,"tool.ts"),controller=new AbortController(),stop=Error("capacity cancelled");
 mkdirSync(entry.directory,{recursive:true});
 let entered!:()=>void;
 const started=new Promise<void>(resolve=>{entered=resolve;});
 const pending=resolveSealedImplementationV1(root,entry,{
  current:true,signal:controller.signal,environment:{},policy:{...sealedPolicyV1,lock:{...sealedPolicyV1.lock,busyTimeoutMilliseconds:0}},
  due:async()=>{entered();await new Promise<void>((_resolve,reject)=>controller.signal.addEventListener("abort",()=>reject(stop),{once:true}));},
  capture:async()=>{throw Error("cancelled capture ran");},write:()=>{}
 }).then(()=>undefined,error=>error);
 try{
  await started;
  const probe=new Database(entry.lock);
  try{probe.exec("PRAGMA busy_timeout=0");probe.exec("BEGIN EXCLUSIVE");const available=true;probe.exec("ROLLBACK");expect(available).toBe(vectors.cancellationReleasesLock);}
  finally{probe.close();}
 }finally{
  controller.abort();
  expect(await pending).toBe(stop);
  rmSync(root,{recursive:true,force:true});
 }
});
