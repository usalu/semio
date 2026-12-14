import {test} from "bun:test";
import assert from "node:assert/strict";
import {spawnSync} from "node:child_process";
import {mkdir,mkdtemp,realpath,rm,writeFile} from "node:fs/promises";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {readWasmDiscoveryObservationV1} from "../../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🕸️wasm-build/📋️manifest/🟦️.ts";
import {playgroundSurfaceDiscoveryInvalidatedV1} from "../🟦️.ts";
import fixture from "./🔣️.json" with {type:"json"};

test("authored and absent Surface source candidates are checked against the live workspace",async()=>{
 const oracle=spawnSync(process.platform==="win32"?"python":"python3",["-I","-c","import hashlib, json, sys\nfixture=json.load(sys.stdin)\nproofs=[]\nfor case in fixture[\"cases\"]:\n    rows=[]\n    for path,body in zip(fixture[\"files\"],case[\"before\"]):\n        row={\"path\":path,\"kind\":\"absent\"}\n        if body is not None:\n            data=body.encode(\"utf-8\")\n            row={\"path\":path,\"kind\":\"file\",\"digest\":hashlib.sha256(data).hexdigest(),\"bytes\":len(data)}\n        rows.append(row)\n    canonical=json.dumps({\"version\":1,\"rows\":rows},ensure_ascii=False,separators=(\",\",\":\")).encode()\n    proofs.append({\"version\":1,\"coverage\":\"admitted-discovery-only\",\"sha256\":hashlib.sha256(canonical).hexdigest(),\"absent\":case[\"before\"].count(None),\"rows\":rows})\nprint(json.dumps(proofs))\n"],{input:JSON.stringify(fixture),encoding:"utf8",timeout:5000});
 assert.ifError(oracle.error);
 assert.equal(oracle.status,0,oracle.stderr);
 const observations=JSON.parse(oracle.stdout) as unknown[];
 const parent=await mkdtemp(join(await realpath(tmpdir()),"surface-discovery-"));
 const control={signal:new AbortController().signal,remainingMilliseconds:()=>60000,publish(){},async yieldContinuation(){}};
 try{
  for(const [index,row] of fixture.cases.entries()){
   const root=join(parent,String(index));
   await mkdir(root);
   for(const [ordinal,text] of row.current.entries()){
    if(text===null)continue;
    const file=join(root,fixture.files[ordinal]!);
    await mkdir(dirname(file),{recursive:true});
    await writeFile(file,text);
   }
   const discovery=readWasmDiscoveryObservationV1(observations[index]);
   assert(discovery);
   assert.equal(await playgroundSurfaceDiscoveryInvalidatedV1(root,discovery,control),row.invalidated,row.id);
  }
  assert.equal(await playgroundSurfaceDiscoveryInvalidatedV1(parent,undefined,control),false);
  const cancel=new AbortController(),reason=Error("client cancelled");
  cancel.abort(reason);
  await assert.rejects(playgroundSurfaceDiscoveryInvalidatedV1(parent,undefined,{...control,signal:cancel.signal}),error=>error===reason);
 }finally{await rm(parent,{recursive:true});}
});
