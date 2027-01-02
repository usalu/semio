import assert from "node:assert/strict";
import { mkdir, mkdtemp, readFile, rm, writeFile } from "node:fs/promises";
import { dirname, join } from "node:path";
import { test } from "bun:test";
import { landCheckoutV1, landChangesetV1, landClosureIdentityV1, readLandPolicyV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🟦️.ts";
import { STAGE_RUN_PROTOCOL_V1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🎭️stage-run/🟦️.ts";
import { stageLockBatchV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🎭️stage-run/🔒️lock/🟦️.ts";

test("source-only lock batch verifies its manifest inventory without querying unrelated workspace owners",async()=>{
  const dir=await mkdtemp(join(import.meta.dirname,"🗑️generated","lock-neutral-"));
  const root=join(dir,"live"),input=join(dir,"stage"),other=join(dir,"alternate"),output=join(dir,"locks"),source="✏️s/leaf/source.txt",otherSource="✏️s/leaf/other.txt";
  async function put(base:string,path:string,content:string) {
    await mkdir(dirname(join(base,path)),{recursive:true});
    await writeFile(join(base,path),content);
  }
  try {
    await put(root,source,"before\n");
    await put(root,otherSource,"before\n");
    await put(root,"✏️s/other/Cargo.toml","[workspace]\n[package]\nname = 'other'\nversion = '0.1.0'\n[dependencies]\nmissing = {workspace=true}\n");
    const original=readLandPolicyV1();
    const policy={...original,areas:[{prefix:"✏️s",area:"derive",cadence:"closure"}]};
    const directories=[input,other];
    for(const [directory,path] of [[input,source],[other,otherSource]] as const){
      landCheckoutV1(root,directory,[path],{lane:"T1",title:"source fixture"},root,policy);
      await put(directory,"tree/"+path,"after\n");
    }
    const closure=landClosureIdentityV1(directories.map(path=>landChangesetV1(path,policy)));
    for(const directory of directories){
      const stagePath=join(directory,"stage.json");
      const stage=JSON.parse(await readFile(stagePath,"utf8"));
      await writeFile(stagePath,JSON.stringify({...stage,closure}));
    }
    const result=await stageLockBatchV1({root,directory:output,inputs:directories,files:[],language:"en",environment:process.env},{
      policy,journal:null,overlayBase:join(dir,"overlay"),rule:{...STAGE_RUN_PROTOCOL_V1,maximumOverlayCharacters:512},
      async build(_root,overlay){await put(overlay,".land-overlay","1\n");},
      async cargo(){throw Error("Neutral batch started Cargo");},
    });
    assert.equal(result.status,"passed",result.lines.join("\n"));
    const receipt=landChangesetV1(output,policy);
    assert.deepEqual(receipt.entries,[]);
    assert.match(receipt.stage.manifestInventory??"",/^[a-f0-9]{64}$/u);
    assert.equal(receipt.stage.closure,closure);
    assert.equal(await readFile(join(root,source),"utf8"),"before\n");
  } finally {await rm(dir,{recursive:true,force:true});}
});
