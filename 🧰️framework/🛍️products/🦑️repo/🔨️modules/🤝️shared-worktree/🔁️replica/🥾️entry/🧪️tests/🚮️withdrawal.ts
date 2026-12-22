import {afterAll,expect,test} from "bun:test";
import {existsSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {join} from "node:path";
import {nativeKeptV1,nativePublicationV1,nativeRecordsBoundedV1,nativeRecordsV1,nativeUpgradeV1,nativeWithdrawalHoldsV1,nativeWithdrawalTextV1,promoteNativeV1,promoteVerifiedNativeV1,publishNativeV1,withdrawNativeV1} from "../🟨️.mjs";
import nativeSchema from "../../🔄️native/🧬️schema/🔣️.json" with {type:"json"};
import nativeFixture from "../../🔄️native/🧪️tests/🧫️fixtures/🔣️.json" with {type:"json"};
import {cleanEnvironment,sandbox,scratch,sha,sourceDirectory} from "./🧰️support.ts";

afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});

const target="darwin-aarch64";

test("the withdrawal texts and the release and withdrawal policy of the boot program are the ones of the native schema",()=>{
 expect(nativeWithdrawalTextV1).toEqual(nativeSchema.definitions.WithdrawalText.const);
 expect(nativePublicationV1.release).toEqual(nativeSchema.definitions.Publication.const.release);
 expect(nativePublicationV1.withdrawal).toEqual(nativeSchema.definitions.Publication.const.withdrawal);
 for(const row of Object.values(nativeWithdrawalTextV1))expect(row.en!==row.de&&row.en.length>0&&row.de.length>0).toBe(true);
});

test("pruning keeps the newest promoted record and withdrawal markers hold as the shared vectors say",()=>{
 for(const row of nativeFixture.prune)expect(nativeKeptV1(row.records,row.keep).map(item=>item.sha256),row.name).toEqual(row.kept);
 for(const row of nativeFixture.withdrawal)expect(nativeWithdrawalHoldsV1(row.record,row.marker),row.name).toBe(row.holds);
});

test("a record holds the members of its release named by their sha256 in release.json, and a release file with a foreign member offers nothing",()=>{
 const box=sandbox("release",{store:true}),binary=join(box.base,"repo"),receipt=join(box.base,"release-source.json"),inputs=join(box.base,"native-inputs.json"),dispatcher=join(box.base,"repo-dispatch");
 writeFileSync(binary,"frontend");writeFileSync(receipt,"{\"receipt\":1}\n");writeFileSync(inputs,"{\"inputs\":1}\n");writeFileSync(dispatcher,"dispatcher");
 expect(publishNativeV1(box.store,binary,{target,publisher:"g1-server",nowMs:1000,release:{receipt,inputs,dispatcher}})).toBe(true);
 const [row]=nativeRecordsV1(box.store,target);
 expect(row!.release).toEqual({receipt:sha("{\"receipt\":1}\n"),dispatcher:sha("dispatcher"),inputs:sha("{\"inputs\":1}\n")});
 for(const name of ["release-source.json","native-inputs.json","repo-dispatch"])expect(existsSync(join(row!.directory,name)),name).toBe(true);
 writeFileSync(binary,"plain");
 expect(publishNativeV1(box.store,binary,{target,publisher:"g1-server",nowMs:2000})).toBe(true);
 expect(nativeRecordsV1(box.store,target)[0]!.release).toBeNull();
 expect(JSON.parse(readFileSync(join(row!.directory,nativePublicationV1.record),"utf8")).release,"the record itself keeps its shape for every daemon").toBeUndefined();
 const file=join(row!.directory,nativePublicationV1.release.file),value=JSON.parse(readFileSync(file,"utf8"));
 writeFileSync(file,JSON.stringify({...value,extra:1}));
 expect(nativeRecordsV1(box.store,target).map(item=>[item.publishedAtMs,item.release])).toEqual([[2000,null],[1000,null]]);
 writeFileSync(binary,"empty member");writeFileSync(receipt,"");
 expect(()=>publishNativeV1(box.store,binary,{target,publisher:"g1-server",nowMs:3000,release:{receipt,inputs}})).toThrow(/ \/ /u);
});

test("a burst of unpromoted publications never prunes the newest promoted record, a newer promotion releases it",()=>{
 const box=sandbox("prune",{store:true}),binary=join(box.base,"repo");
 writeFileSync(binary,"promoted");publishNativeV1(box.store,binary,{target,publisher:"g1-server",nowMs:1000});
 promoteNativeV1(box.store,{target,flight:"dwell:g1-server",nowMs:1500});
 for(const [index,body] of ["two","three","four","five","six"].entries()){writeFileSync(binary,body);publishNativeV1(box.store,binary,{target,publisher:"g1-server",nowMs:2000+index});}
 const held=nativeRecordsV1(box.store,target);
 expect(held.map(row=>row.publishedAtMs)).toEqual([2004,2003,2002,2001,1000]);
 expect(held[4]!.promoted).toBe(true);
 promoteNativeV1(box.store,{target,flight:"dwell:g1-server",nowMs:3000});
 writeFileSync(binary,"seven");publishNativeV1(box.store,binary,{target,publisher:"g1-server",nowMs:4000});
 expect(nativeRecordsV1(box.store,target).map(row=>row.publishedAtMs)).toEqual([4000,2004,2003,2002]);
});

test("a withdrawn record is never promoted, staged or kept, its binary goes back to the promoted one, and the verb runs from the source entry",async()=>{
 const box=sandbox("withdraw",{store:true}),binary=join(box.base,"repo"),program=join(sourceDirectory,"🟨️.mjs");
 const run=(...args:string[])=>Bun.spawnSync(["node",program,"withdraw",...args],{env:{...cleanEnvironment(),SEMIO_FLEET_ENTRY_DIR:join(box.base,"no-entry")},stdout:"pipe",stderr:"pipe"});
 writeFileSync(binary,"good");publishNativeV1(box.store,binary,{target,publisher:"g1-server",nowMs:1000});
 promoteNativeV1(box.store,{target,flight:"flight-good",nowMs:1100});
 writeFileSync(binary,"bad");publishNativeV1(box.store,binary,{target,publisher:"g1-server",nowMs:2000});
 const bad=sha("bad"),good=sha("good");
 promoteNativeV1(box.store,{target,sha256:bad,flight:"flight-bad",nowMs:2100});
 expect(run("--sha256",bad,"--store",box.store,"--target",target,"--by","g1-server").exitCode,"no reason").toBe(2);
 expect(()=>withdrawNativeV1(box.store,{target,sha256:bad,reason:"x".repeat(513),by:"g1-server"})).toThrow(/ \/ /u);
 expect(()=>withdrawNativeV1(box.store,{target,sha256:"9".repeat(64),reason:"crashes",by:"g1-server"})).toThrow(/no published/u);
 const ran=run("--sha256",bad,"--store",box.store,"--target",target,"--reason","crashes on start","--by","g1-server");
 expect(ran.exitCode,ran.stderr.toString()).toBe(0);
 const said=JSON.parse(ran.stdout.toString().trim());
 expect([said.withdrawn,said.already,said.message]).toEqual([true,false,`The native binary ${bad.slice(0,12)} of ${target} is withdrawn: crashes on start / Die native Binärdatei ${bad.slice(0,12)} von ${target} ist zurückgezogen: crashes on start`]);
 expect(withdrawNativeV1(box.store,{target,sha256:bad,reason:"again",by:"g1-server"})).toEqual({withdrawn:false,already:true,target,sha256:bad});
 const held=nativeRecordsV1(box.store,target),bounded=await nativeRecordsBoundedV1(box.store,target,5000);
 for(const rows of [held,bounded])expect(rows.map(row=>[row.sha256,row.promoted,row.withdrawn])).toEqual([[bad,false,"crashes on start"],[good,true,null]]);
 expect(()=>promoteNativeV1(box.store,{target,sha256:bad,flight:"flight-again"})).toThrow(/never promoted/u);
 expect(await promoteVerifiedNativeV1(box.store,{launched:bad,uptimeMs:nativePublicationV1.promotionDwellMilliseconds,rebaselineAgeMs:null,healthy:true,flight:"dwell:g1-m01",milliseconds:5000})).toBe(false);
 expect(nativeUpgradeV1({records:held,installed:{sha256:bad,mtimeMs:Date.now(),sourceDigest:null},target,nowMs:3000})).toEqual({action:"stage",sha256:good});
 for(const [index,body] of ["three","four","five","six"].entries()){writeFileSync(binary,body);publishNativeV1(box.store,binary,{target,publisher:"g1-server",nowMs:5000+index});}
 const after=nativeRecordsV1(box.store,target);
 expect(after).toHaveLength(5);
 expect(after.some(row=>row.sha256===bad)).toBe(false);
 expect(after[4]!.sha256).toBe(good);
 expect(run("--sha256",bad,"--store",box.store,"--target",target,"--reason","gone","--by","g1-server").exitCode,"a pruned record cannot be withdrawn").toBe(3);
});
