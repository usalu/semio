import {expect,test} from "bun:test";
import {mkdtempSync,readFileSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {spawnSync} from "node:child_process";
import {testPythonV1} from "../../../../../🧪️testing/🧰️toolchain/🟦️.ts";
import {NATIVE_BUILD_DRIVER_POLICY_V1,nativeBuildGenerationV1,nativeBuildSetMarkerV1,writeNativeBuildSetMarkerV1} from "../../🟦️.ts";
import {cacheLedgerV1,readCacheSupersedeManifestV1} from "../../../../../../../🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🧾️ledger/🟦️.ts";

const corpus=JSON.parse(readFileSync(join(import.meta.dir,"🔣️.json"),"utf8")) as any;
const model=(()=>{const run=spawnSync(testPythonV1()??"python3",["-I",join(import.meta.dir,"🐍️.py"),join(import.meta.dir,"🔣️.json")],{encoding:"utf8"});expect(run.status,run.stderr).toBe(0);return JSON.parse(run.stdout) as any[];})();

test("a build marker names the component set and the start, as the independent Python model computes it",()=>{
 corpus.cases.forEach((row:any,at:number)=>{
  const marker=nativeBuildSetMarkerV1(row.plan,row.startedMs);
  expect(marker,row.name).toEqual(model[at]);
  expect(readCacheSupersedeManifestV1(JSON.stringify(marker)),row.name).toEqual({family:model[at].set,startedMs:row.startedMs});
 });
 for(const[left,right]of corpus.sameSet)expect(nativeBuildSetMarkerV1(corpus.cases[left].plan,1).set).toBe(nativeBuildSetMarkerV1(corpus.cases[right].plan,2).set);
 for(const[left,right]of corpus.differentSet)expect(nativeBuildSetMarkerV1(corpus.cases[left].plan,1).set).not.toBe(nativeBuildSetMarkerV1(corpus.cases[right].plan,1).set);
});

test("a fresh generation holds its marker under the name the ledger supersedes by; a warm run directory holds none",()=>{
 expect(NATIVE_BUILD_DRIVER_POLICY_V1.setMarker).toBe(cacheLedgerV1().areas.find(area=>area.id==="component-builds")!.collect!.supersede!.manifest);
 const root=mkdtempSync(join(tmpdir(),"nb-marker-")),shared={target:join(root,"t"),build:join(root,"b")};
 try{
  const fresh=nativeBuildGenerationV1("fresh",root,shared),warm=nativeBuildGenerationV1("warm",root,shared);
  writeNativeBuildSetMarkerV1(fresh,corpus.cases[0].plan,corpus.cases[0].startedMs);writeNativeBuildSetMarkerV1(warm,corpus.cases[0].plan,corpus.cases[0].startedMs);
  expect(JSON.parse(readFileSync(join(fresh.root,NATIVE_BUILD_DRIVER_POLICY_V1.setMarker),"utf8"))).toEqual(model[0]);
  expect(()=>readFileSync(join(warm.root,NATIVE_BUILD_DRIVER_POLICY_V1.setMarker))).toThrow();
 }finally{rmSync(root,{recursive:true,force:true});}
});
